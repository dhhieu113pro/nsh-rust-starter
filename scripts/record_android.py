#!/usr/bin/env python3
"""Install-free Android smoke of the already installed packaged app, with video."""
import csv
import io
import pathlib
import re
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

def locate(text, until=9):
    wanted = normalize(text)
    end = time.monotonic() + until
    while True:
        png = adb("exec-out", "screencap", "-p", capture=True)
        out = subprocess.run(["tesseract", "stdin", "stdout", "-l", "vie+eng", "--psm", "11", "tsv"],
                             input=png, capture_output=True, check=True).stdout.decode()
        lines = {}
        for row in csv.DictReader(io.StringIO(out), delimiter="\t"):
            if row.get("level") != "5" or not row.get("text", "").strip():
                continue
            key = tuple(row[k] for k in ("page_num", "block_num", "par_num", "line_num"))
            lines.setdefault(key, []).append(row)
        for words in lines.values():
            got = normalize(" ".join(w["text"] for w in words))
            if wanted != got and wanted not in got:
                continue
            left, top = min(int(w["left"]) for w in words), min(int(w["top"]) for w in words)
            right = max(int(w["left"]) + int(w["width"]) for w in words)
            bottom = max(int(w["top"]) + int(w["height"]) for w in words)
            return ((left + right) // 2, (top + bottom) // 2)
        if time.monotonic() >= end:
            (OUT / "last-screen.png").write_bytes(png)
            raise AssertionError(f"Not visible: {text!r}. OCR: {[normalize(' '.join(w['text'] for w in line)) for line in lines.values()]}")
        time.sleep(.35)

def tap(text):
    x, y = locate(text)
    adb("shell", "input", "tap", str(x), str(y))
    time.sleep(.35)

def entry(label, text, replace=False):
    # The label is above its input. Read the screen size so the offset is proportional.
    x, y = locate(label)
    size = adb("shell", "wm", "size", capture=True).decode()
    width = int(re.findall(r"(\d+)x(\d+)", size)[-1][0])
    adb("shell", "input", "tap", str(x), str(y + max(20, int(width * .045))))
    time.sleep(.50)
    if replace:
        adb("shell", "input", "keyevent", "KEYCODE_MOVE_END", *["KEYCODE_DEL"] * 8)
    adb("shell", "input", "text", text.replace(" ", "%s"))
    adb("shell", "input", "keyevent", "4")
    time.sleep(.38)

def launch():
    adb("shell", "monkey", "-p", PKG, "-c", "android.intent.category.LAUNCHER", "1")
    locate("Đơn hàng", until=20)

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
    locate("Không có đơn hàng.")
    time.sleep(.8)
    tap("Tạo đơn")
    entry("Tên khách hàng", "Khach Demo")
    entry("Mặt hàng", "Tra dao")
    entry("Số lượng", "2", replace=True)
    entry("Đơn giá", "35000")
    tap("Lưu đơn")
    locate("70.000")
    time.sleep(.8)
    tap("Sửa đơn")
    entry("Số lượng", "3", replace=True)
    tap("Đã giao")
    tap("Lưu đơn")
    locate("105.000")
    time.sleep(.8)
    adb("shell", "am", "force-stop", PKG)
    launch()
    locate("105.000")
    locate("Trạng thái: Đã giao")
    (OUT / "reopened.png").write_bytes(adb("exec-out", "screencap", "-p", capture=True))
    print("PASS: installed Android APK; created, edited, delivered and reopened SQLite order")
    time.sleep(1.4)
finally:
    subprocess.run(["adb", "shell", "pkill", "-INT", "screenrecord"], check=False)
    try:
        rec.wait(timeout=10)
    except subprocess.TimeoutExpired:
        rec.terminate()
    subprocess.run(["adb", "pull", REMOTE, str(OUT / "So-Don-Android.mp4")], check=False)
