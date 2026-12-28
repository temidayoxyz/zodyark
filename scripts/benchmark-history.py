"""Compare history SQL on synthetic in-memory data. Run from the repository root."""
import sqlite3
import statistics
import time
from pathlib import Path


def main():
    database = sqlite3.connect(":memory:")
    database.execute(
        "CREATE TABLE snapshots(id INTEGER PRIMARY KEY, observed_at TEXT, payload_json TEXT)"
    )
    database.execute("CREATE INDEX stamp ON snapshots(observed_at)")
    database.executemany(
        "INSERT INTO snapshots VALUES(?,?,?)",
        ((i, f"{i:06}", "x" * 500) for i in range(172800)),
    )
    source = Path("crates/zodyark-storage/src/lib.rs").read_text()
    current = "WITH ranked" + source.split('"WITH ranked', 1)[1].split('"', 1)[0]
    original = (
        "SELECT payload_json FROM snapshots WHERE observed_at >= ? AND observed_at <= ? "
        "ORDER BY observed_at ASC LIMIT ?"
    )
    for name, sql in [("oldest only", original), ("full range", current)]:
        timings = []
        for _ in range(5):
            start = time.perf_counter()
            rows = database.execute(sql, ("000000", "172799", 10000)).fetchall()
            timings.append((time.perf_counter() - start) * 1000)
            assert len(rows) == 10000
        print(name, round(statistics.median(timings), 2), "ms median")


if __name__ == "__main__":
    main()
