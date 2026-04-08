import subprocess
from math import inf


def getRand():
    return int(subprocess.run("./Guessing_Game.exe", capture_output=True).stdout)


max = 0
min = inf
for i in range(1000):
    x = getRand()
    print(x)

    if min > x:
        min = x
    if max < x:
        max = x
print(f"Max: {max}, Min: {min}")
