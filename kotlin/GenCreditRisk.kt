import java.io.File
import kotlin.random.Random

val RATINGS = listOf("AAA","AA","A","BBB","BB","B","CCC","D")

// Rows = from-rating. Realistic-ish: mostly stay, occasionally downgrade, rare upgrade.
// D is absorbing. Probabilities sum to 1 per row.
val TRANS: Map<String, Map<String, Double>> = mapOf(
    "AAA" to mapOf("AAA" to 0.92, "AA" to 0.07, "A" to 0.01),
    "AA"  to mapOf("AAA" to 0.02, "AA" to 0.90, "A" to 0.07, "BBB" to 0.01),
    "A"   to mapOf("AA" to 0.02, "A" to 0.88, "BBB" to 0.08, "BB" to 0.02),
    "BBB" to mapOf("A" to 0.03, "BBB" to 0.85, "BB" to 0.09, "B" to 0.02, "CCC" to 0.01),
    "BB"  to mapOf("BBB" to 0.04, "BB" to 0.80, "B" to 0.11, "CCC" to 0.04, "D" to 0.01),
    "B"   to mapOf("BB" to 0.05, "B" to 0.74, "CCC" to 0.13, "D" to 0.08),
    "CCC" to mapOf("B" to 0.03, "CCC" to 0.62, "D" to 0.35),
    "D"   to mapOf("D" to 1.0)
)

fun sampleNext(from: String, rng: Random): String {
    val row = TRANS.getValue(from)
    val r = rng.nextDouble()
    var acc = 0.0
    for ((to, p) in row) { acc += p; if (r <= acc) return to }
    return row.keys.last()
}

fun main() {
    val rng = Random(42)
    val out = File("credit_migrations.csv").bufferedWriter()
    out.write("loan_id,period,rating\n")
    var loanId = 5000
    repeat(2000) {            // 2000 loans
        var rating = RATINGS[rng.nextInt(0, 4)]   // start AAA..BBB (investment grade)
        val horizon = rng.nextInt(4, 11)          // 4..10 periods (censoring!)
        for (t in 0..horizon) {
            out.write("$loanId,$t,$rating\n")
            if (rating == "D") break
            rating = sampleNext(rating, rng)
        }
        loanId++
    }
    out.close()
    println("Wrote credit_migrations.csv")
}
