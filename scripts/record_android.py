#!/usr/bin/env python3
"""Install-free Android smoke of the already installed packaged app, with video."""
import csv
import io
from PIL import Image
import pathlib
import subprocess
import time
import unicodedata

PKG = "dev.vieai.nshstarter"
OUT = pathlib.Path("test-recordings")
OUT.mkdir(exist_ok=True)
REMOTE = "/sdcard/nsh-so-don.mp4"

def adb(*args, capture=False):
    return subprocess.run(["adb", *args], check=True, capture_output=capture).stdout

def normalize(text):
    return " ".join(
        "".join(c for c in unicodedata.normalize("NFKD", text.lower().replace("đ", "d"))
                if not unicodedata.combining(c)).split()
    )

def locate(text, until=10, *, bottom_first=False):
    wanted = normalize(text)
    end = time.monotonic() + until
    while True:
        png = adb("exec-out", "screencap", "-p", capture=True)
        out = subprocess.run(["tesseract", "stdin", "stdout", "-l", "vie+eng", "--psm", "11", "tsv"],
                             input=png, capture_output=True, check=True).stdout.decode()
        lines = {}
        for row in csv.DictReader(io.StringIO(out), delimiter="\t", quoting=csv.QUOTE_NONE):
            if row.get("level") != "5" or not row.get("text", "").strip():
                continue
            key = tuple(row[k] for k in ("page_num", "block_num", "par_num", "line_num"))
            lines.setdefault(key, []).append(row)
        for words in (reversed(lines.values()) if bottom_first else lines.values()):
            got = normalize(" ".join(w["text"] for w in words))
            if wanted != got and wanted not in got and not (wanted.replace('.', '').isdigit() and wanted.replace('.', '') in ''.join(c for c in got if c.isdigit())):
                continue
            left, top = min(int(w["left"]) for w in words), min(int(w["top"]) for w in words)
            right = max(int(w["left"]) + int(w["width"]) for w in words)
            bottom = max(int(w["top"]) + int(w["height"]) for w in words)
            return ((left + right) // 2, (top + bottom) // 2)
        if time.monotonic() >= end:
            (OUT / "last-screen.png").write_bytes(png)
            raise AssertionError(f"Not visible: {text!r}. OCR: {[normalize(' '.join(w['text'] for w in line)) for line in lines.values()]}")
        time.sleep(.35)

def tap(text, *, bottom_first=False):
    x, y = locate(text, bottom_first=bottom_first)
    adb("shell", "input", "tap", str(x), str(y))
    time.sleep(.35)

def plus_for(title):
    # Locate each product label, then the saturated blue + button to its right.
    x, y = locate(title)
    im = Image.open(io.BytesIO(adb("exec-out", "screencap", "-p", capture=True))).convert("RGB")
    width, height = im.size
    best = []
    for yy in range(y, min(height, y + width // 7), 4):
        for xx in range(max(0, x - width // 23), min(width, x + width // 4), 4):
            r, g, b = im.getpixel((xx, yy))
            if abs(r-36)<12 and abs(g-107)<12 and abs(b-223)<12:
                best.append((xx, yy))
    if not best:
        (OUT / "last-screen.png").write_bytes(adb("exec-out", "screencap", "-p", capture=True))
        raise AssertionError(f"Cannot find add button beside {title!r}")
    # A nearby card can be in the scan; prefer the first blue cluster to the right.
    left = min(p[0] for p in best)
    points = [(xx, yy) for xx, yy in best if xx < left + width // 11]
    xx = sum(p[0] for p in points)//len(points)
    yy = sum(p[1] for p in points)//len(points)
    adb("shell", "input", "tap", str(xx), str(yy))
    time.sleep(.45)

def launch():
    adb("shell", "monkey", "-p", PKG, "-c", "android.intent.category.LAUNCHER", "1")
    locate("Sổ Đơn", until=22)

adb("shell", "wm", "size", "1080x1920")
adb("shell", "wm", "density", "440")
adb("shell", "settings", "put", "global", "window_animation_scale", "0")
adb("shell", "settings", "put", "global", "transition_animation_scale", "0")
adb("shell", "settings", "put", "system", "show_touches", "1")
adb("shell", "input", "keyevent", "82")
launch()
subprocess.run(["adb", "shell", "rm", "-f", REMOTE], check=True)
rec = subprocess.Popen(["adb", "shell", "screenrecord", "--time-limit", "120",
                        "--size", "1080x1920", "--bit-rate", "4000000", REMOTE])
try:
    locate("Cà phê sữa đá")
    time.sleep(.8)
    plus_for("Bạc xỉu dừa")
    plus_for("Cà phê muối")
    locate("74.000")
    tap("Xem đơn")
    locate("Chuyển khoản")
    tap("Xác nhận đã nhận")
    locate("Đã lưu đơn")
    adb("shell", "am", "force-stop", PKG)
    launch()
    tap("Đơn hàng")
    locate("74.000")
    locate("Chuyển khoản")
    (OUT / "reopened.png").write_bytes(adb("exec-out", "screencap", "-p", capture=True))
    print("PASS: installed Android APK; selected two drinks, confirmed transfer, reopened SQLite history")
    time.sleep(1.4)
finally:
    subprocess.run(["adb", "shell", "pkill", "-INT", "screenrecord"], check=False)
    try:
        rec.wait(timeout=10)
    except subprocess.TimeoutExpired:
        rec.terminate()
    subprocess.run(["adb", "pull", REMOTE, str(OUT / "So-Don-Android.mp4")], check=False)
