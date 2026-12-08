"""Label settings-file mutants with EC-Lab's own checks, on Windows.

EC-Lab must be running in OLE-COM mode, and the comtypes package must be importable. For each
mutant the script loads the file into one channel with `IEClabExe.LoadSettings`, which modifies
and accepts the channel's settings, and reads what EC-Lab reports:

- rejected: EC-Lab logs a new line in Messages and leaves the channel in Modify mode;
- accepted: the channel is back in Read mode, and the script saves the channel's settings with
  EC-Lab's own Experiment > Save Settings As dialog, so `mutants.py ingest` can tell whether
  EC-Lab kept or changed the value.

In OLE-COM mode EC-Lab answers its own questions with yes (for example "Force dt1 (s) to 0 and
continue ?"); those lines are kept in `messages`.

    python ec_lab_native.py FOLDER OUT --channel 12 --restore linked.mps

FOLDER holds `<id>.mps` files and the manifest.tsv written by `mutants.py materialize`. OUT gets
results.jsonl and `r-<id>.mps` for each accepted mutant. --restore loads a file into the channel
at the end.

The script never starts a measurement: it never calls RunChannel, the only menu command it sends is
Save Settings As, and it refuses a channel whose status is not Stop.
"""
import argparse
import ctypes
import json
import sys
import time
from ctypes import wintypes
from pathlib import Path

SAVE_SETTINGS_AS = 10  # Experiment menu command id in EC-Lab 11.62; Run is 19 and is never sent.
WM_SETTEXT, WM_GETTEXT, WM_GETTEXTLENGTH = 0x000C, 0x000D, 0x000E
WM_COMMAND, WM_CLOSE, BM_CLICK = 0x0111, 0x0010, 0x00F5
STOPPED, DISCONNECTED_FIELD = 0, 31  # MeasureStatus: field 0 is Stop = 0, field 31 is Disconnected = 1

user32 = gdi32 = None


def window_text(h):
    n = user32.GetWindowTextLengthW(h)
    buf = ctypes.create_unicode_buffer(n + 1)
    user32.GetWindowTextW(h, buf, n + 1)
    return buf.value


def class_name(h):
    buf = ctypes.create_unicode_buffer(256)
    user32.GetClassNameW(h, buf, 256)
    return buf.value


def windows(parent=None):
    found = []
    proc = ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)(lambda h, _: found.append(h) or True)
    if parent:
        user32.EnumChildWindows(parent, proc, 0)
    else:
        user32.EnumWindows(proc, 0)
    return found


def rect_of(h):
    r = wintypes.RECT()
    user32.GetWindowRect(h, ctypes.byref(r))
    return r.left, r.top, r.right, r.bottom


def pid_of(h):
    pid = wintypes.DWORD()
    user32.GetWindowThreadProcessId(h, ctypes.byref(pid))
    return pid.value


def main_window():
    for h in windows():
        if class_name(h) == "TfVMP" and window_text(h).startswith("EC-Lab"):
            return h
    raise RuntimeError("EC-Lab main window not found")


def messages(main):
    """Text of the Messages box, newest line first."""
    box = next((h for h in windows(main)
                if class_name(h) == "TRichEdit" and class_name(user32.GetParent(h)) == "TPanel"), None)
    if box is None:
        raise RuntimeError("EC-Lab Messages box not found")
    n = user32.SendMessageW(box, WM_GETTEXTLENGTH, 0, 0)
    buf = ctypes.create_unicode_buffer(n + 1)
    user32.SendMessageW(box, WM_GETTEXT, n + 1, buf)
    return buf.value.replace("\r\n", "\n")


def new_lines(before, after):
    if before and after.endswith(before):
        after = after[: len(after) - len(before)]
    return [line.strip() for line in after.split("\n") if line.strip()]


def red_share(h):
    """Share of red pixels in a panel, painted by the panel itself so it works when covered."""
    left, top, right, bottom = rect_of(h)
    width, height = right - left, bottom - top
    screen = user32.GetDC(0)
    mem = gdi32.CreateCompatibleDC(screen)
    bitmap = gdi32.CreateCompatibleBitmap(screen, width, height)
    old = gdi32.SelectObject(mem, bitmap)
    try:
        if not user32.PrintWindow(h, mem, 0):
            raise RuntimeError("could not capture the status bar")
        red = total = 0
        for x in range(0, width, 2):
            for y in range(0, height, 2):
                c = gdi32.GetPixel(mem, x, y)
                total += 1
                red += (c & 255) > 170 and ((c >> 8) & 255) < 90 and ((c >> 16) & 255) < 90
        return red / max(total, 1)
    finally:
        gdi32.SelectObject(mem, old)
        gdi32.DeleteObject(bitmap)
        gdi32.DeleteDC(mem)
        user32.ReleaseDC(0, screen)


def modify_mode(main):
    """EC-Lab's status bar shows the channel mode right after a lock icon: red "Modify mode"."""
    flow = next(h for h in windows(main) if class_name(h) == "TFlowPanel")
    panels = sorted((h for h in windows(flow) if user32.GetParent(h) == flow and class_name(h) == "TPanel"),
                    key=lambda h: rect_of(h)[0])
    for previous, panel in zip(panels, panels[1:]):
        if rect_of(panel)[0] - rect_of(previous)[2] >= 15:
            return red_share(panel) > 0.3
    raise RuntimeError("mode panel not found in the status bar")


def dialogs(main):
    me = pid_of(main)
    return [h for h in windows() if class_name(h) == "#32770" and user32.IsWindowVisible(h) and pid_of(h) == me]


def dialog_text(h):
    return " | ".join(window_text(c) for c in windows(h) if user32.IsWindowVisible(c) and window_text(c)
                      and class_name(c) in ("Static", "Button"))


def save_settings_as(main, target, timeout=15.0):
    """Save the channel's settings to `target` through EC-Lab's dialog; returns an error or None."""
    if target.exists():
        target.unlink()
    user32.PostMessageW(main, WM_COMMAND, SAVE_SETTINGS_AS, 0)
    end = time.time() + timeout
    dialog = None
    while time.time() < end and dialog is None:
        time.sleep(0.2)
        dialog = next(iter(dialogs(main)), None)
    if dialog is None:
        return "Save Settings As did not open"
    name_box = next((c for c in windows(dialog) if class_name(c) == "Edit" and user32.IsWindowVisible(c)
                     and class_name(user32.GetParent(c)) == "ComboBox"
                     and class_name(user32.GetParent(user32.GetParent(c))) == "FloatNotifySink"), None)
    save = next((c for c in windows(dialog) if class_name(c) == "Button" and user32.GetDlgCtrlID(c) == 1), None)
    if name_box is None or save is None:
        user32.PostMessageW(dialog, WM_CLOSE, 0, 0)
        return "file name box or Save button not found"
    user32.SendMessageW(name_box, WM_SETTEXT, 0, ctypes.c_wchar_p(str(target)))
    user32.PostMessageW(save, BM_CLICK, 0, 0)
    while time.time() < end:
        time.sleep(0.3)
        other = [h for h in dialogs(main) if h != dialog]
        if other:
            text = dialog_text(other[0])
            user32.PostMessageW(other[0], WM_CLOSE, 0, 0)
            return f"unexpected dialog: {window_text(other[0])}: {text}"
        if target.exists() and not user32.IsWindow(dialog):
            time.sleep(0.3)
            return None
    return "timed out waiting for the saved file"


def check_stopped(ec, device, channel):
    """Refuse a channel that may be measuring: it must be disconnected, or report status Stop."""
    values = list(ec.MeasureStatus(device, channel))  # 32 status values, then the function result
    status, ok = values[:32], values[32]
    if status[DISCONNECTED_FIELD] == 1:
        return
    if ok != 1 or status[0] != STOPPED:
        raise RuntimeError(f"channel {channel + 1} is not stopped (status {status[0]}, result {ok})")


def mutant_files(folder):
    manifest = folder / "manifest.tsv"
    if manifest.exists():
        ids = [line.split("\t")[0] for line in manifest.read_text(encoding="utf-8").splitlines()[1:] if line]
        return [folder / f"{i}.mps" for i in ids]
    return sorted(folder.glob("*.mps"))


def run(args):
    from comtypes.client import CreateObject

    ec = CreateObject("EClabCOM.EClabExe")
    main = main_window()
    device, channel = args.device, args.channel - 1
    args.out.mkdir(parents=True, exist_ok=True)
    done = set()
    results_path = args.out / "results.jsonl"
    if results_path.exists():
        done = {json.loads(line)["id"] for line in results_path.read_text(encoding="utf-8").splitlines() if line}
    for path in mutant_files(args.folder):
        if path.stem in done:
            continue
        check_stopped(ec, device, channel)
        before = messages(main)
        returned = ec.LoadSettings(device, channel, str(path.resolve()))
        time.sleep(args.settle)
        result = {"id": path.stem, "LoadSettings": returned, "messages": new_lines(before, messages(main))}
        if modify_mode(main):
            result.update(outcome="rejected", resaved=None)
        else:
            resaved = f"r-{path.stem}.mps"
            error = save_settings_as(main, (args.out / resaved).resolve())
            result.update(outcome="error" if error else "accepted", resaved=None if error else resaved)
            if error:
                result["error"] = error
        with results_path.open("a", encoding="utf-8") as f:
            f.write(json.dumps(result, ensure_ascii=False) + "\n")
        print(f"{result['id']}: {result['outcome']}" + "".join(f"\n  {m}" for m in result["messages"]))
    if args.restore:
        check_stopped(ec, device, channel)
        ec.LoadSettings(device, channel, str(args.restore.resolve()))
        time.sleep(args.settle)
        print(f"restored {args.restore.name}: {'Modify' if modify_mode(main) else 'Read'} mode")


def main():
    global user32, gdi32
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("folder", type=Path, help="folder written by mutants.py materialize")
    parser.add_argument("out", type=Path, help="folder for results.jsonl and the re-saved files")
    parser.add_argument("--channel", type=int, required=True, help="channel number as EC-Lab shows it, from 1")
    parser.add_argument("--device", type=int, default=0, help="device index in EC-Lab, from 0")
    parser.add_argument("--restore", type=Path, help="settings file to load into the channel at the end")
    parser.add_argument("--settle", type=float, default=1.0, help="seconds to wait after each load")
    args = parser.parse_args()
    if sys.platform != "win32":
        parser.exit(2, "ec_lab_native: runs on Windows next to EC-Lab\n")
    user32, gdi32 = ctypes.windll.user32, ctypes.windll.gdi32
    run(args)


if __name__ == "__main__":
    main()
