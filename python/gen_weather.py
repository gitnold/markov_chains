import pathlib
import random, json
from pathlib import Path
from collections import defaultdict

STATES = ["S", "C", "R"]

# hidden "true" transitions the simulator uses (you will NOT use these directly)
true_trans = {
    "S": [0.60, 0.30, 0.10],
    "C": [0.30, 0.40, 0.30],
    "R": [0.20, 0.30, 0.50],
}

def simulate(n_days=5000, seed=42):
    random.seed(seed)
    seq = [random.choice(STATES)]
    for _ in range(n_days - 1):
        seq.append(random.choices(STATES, weights=true_trans[seq[-1]])[0])
    return seq

def count_transitions(seq):
    counts = defaultdict(lambda: defaultdict(int))
    for a, b in zip(seq, seq[1:]):
        counts[a][b] += 1
    return counts

if __name__ == "__main__":
    seq = simulate()
    counts = count_transitions(seq)
    # save raw counts AND raw sequence so you can redo it manually
    with open("weather_sequence.json", "w") as f:
        json.dump(seq, f)
    with open("weather_counts.json", "w") as f:
        json.dump({a: dict(counts[a]) for a in STATES}, f, indent=2)
    print("Rows: from-state, Cols: to-state")
    print(dict(counts))

    rust_data_file = Path("../data/weather_sequence.txt")
    data_str = "".join(seq)
    with open(rust_data_file, "w", encoding="utf-8") as file:
        file.write(data_str)
