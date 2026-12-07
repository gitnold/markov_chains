import random, csv, datetime

random.seed(7)

STATES = ["Land", "Browse", "Cart", "Checkout", "Purchase", "Exit"]
# realistic-ish funnel with friction and drop-off
trans = {
    "Land":     [("Browse",0.55),("Exit",0.35),("Cart",0.10)],
    "Browse":   [("Browse",0.25),("Cart",0.30),("Exit",0.40),("Land",0.05)],
    "Cart":     [("Cart",0.10),("Checkout",0.45),("Browse",0.20),("Exit",0.25)],
    "Checkout": [("Purchase",0.60),("Cart",0.15),("Exit",0.25)],
    "Purchase": [("Exit",0.90),("Browse",0.10)],
    "Exit":     [("Exit",1.0)],
}

def walk(uid, start_ts):
    state = "Land"
    t = start_ts
    rows = []
    for _ in range(60):
        rows.append((uid, t.isoformat(), state))
        if state == "Exit":
            break
        nxt = random.choices([s for s,_ in trans[state]],
                             weights=[w for _,w in trans[state]])[0]
        state = nxt
        t += datetime.timedelta(seconds=random.randint(10,300))
    return rows

rows = []
uid = 1000
for _ in range(3000):              # 3000 user sessions
    rows += walk(uid, datetime.datetime(2024,1,1))
    uid += 1

with open("clickstream.csv","w",newline="") as f:
    w = csv.writer(f)
    w.writerow(["user_id","timestamp","state"])
    w.writerows(rows)

print(f"Wrote {len(rows)} rows, {uid-1000} sessions")
