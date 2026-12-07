import java.io.File
import kotlin.random.Random

// Small hand-curated corpus — swap for any .txt you like
val CORPUS = """
the quick brown fox jumps over the lazy dog
the lazy dog sleeps in the sun
the sun is bright and the sky is blue
a quick fox is clever and the clever fox runs
the dog runs and the fox jumps and the sun shines
a bright sky and a clever fox and a lazy dog
the fox sleeps and the dog runs in the sun
""".trimIndent()

fun main() {
    val words = CORPUS.split(Regex("\\s+")).filter { it.isNotBlank() }
    val rng = Random(7)

    // 1) Raw token stream with sentence boundaries as <s> and </s>
    val tokens = mutableListOf<String>()
    CORPUS.lines().forEach { line ->
        tokens.add("<s>")
        tokens.addAll(line.split(" "))
        tokens.add("</s>")
    }

    File("bigram_tokens.txt").writeText(tokens.joinToString(" "))

    // 2) Transition counts (sparse map) — feed this to your manual builder
    val counts = mutableMapOf<String, MutableMap<String, Int>>()
    for (i in 0 until tokens.size - 1) {
        counts.getOrPut(tokens[i]) { mutableMapOf() }
            .merge(tokens[i+1], 1, Int::plus)
    }
    File("bigram_counts.tsv").bufferedWriter().use { w ->
        w.write("from\tto\tcount\n")
        counts.forEach { (from, tos) -> tos.forEach { (to, c) -> w.write("$from\t$to\t$c\n") } }
    }

    // 3) Sample generated sentences from the (already Markovian) corpus
    File("bigram_generated.txt").bufferedWriter().use { w ->
        repeat(20) {
            var word = "<s>"
            val sent = mutableListOf<String>()
            repeat(30) {
                val row = counts[word] ?: return@repeat
                val total = row.values.sum()
                var r = rng.nextInt(total)
                var chosen = "</s>"
                for ((to, c) in row) { r -= c; if (r < 0) { chosen = to; break } }
                if (chosen == "</s>") return@repeat
                sent.add(chosen); word = chosen
            }
            w.write(sent.joinToString(" ") + "\n")
        }
    }
    println("Wrote bigram_tokens.txt, bigram_counts.tsv, bigram_generated.txt")
}
