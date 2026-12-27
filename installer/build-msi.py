#!/usr/bin/env python3
"""Build Suzu MSI on Linux.

Why not plain WiX: WiX v5 dotnet tool rejects Directory/@Name on Linux
(WIX0389), WiX v3 light.exe needs native winterop.dll for cabinets, and
wixl has no UI support. So: wixl builds the core MSI (files, upgrade,
sequences), then the standard WixUI_InstallDir wizard tables are taken
from the official WiX 3.11 WixUIExtension library and injected with
msibuild. Result is a normal MSI with the standard Windows Installer
wizard, per-user, no admin.
"""
import pathlib, re, shutil, struct, subprocess, sys
import xml.etree.ElementTree as ET
import xml.sax.saxutils as xu

REPO = pathlib.Path(__file__).resolve().parent.parent
EXE = REPO / "target/x86_64-pc-windows-msvc/release/suzu.exe"
OUT = REPO / "Suzu-Setup-0.1.4-prototype.msi"
WORK = REPO / "installer/.msi-build"
WIX311 = WORK / "wix311"

DIALOGS = {
    "BrowseDlg", "CancelDlg", "DiskCostDlg", "ErrorDlg", "ExitDialog",
    "FatalError", "FilesInUse", "InstallDirDlg", "InvalidDirDlg",
    "LicenseAgreementDlg", "MaintenanceTypeDlg", "MaintenanceWelcomeDlg",
    "MsiRMFilesInUse", "OutOfDiskDlg", "OutOfRbDiskDlg", "PrepareDlg",
    "ProgressDlg", "ResumeDlg", "UserExit", "VerifyReadyDlg",
    "WaitForCostingDlg", "WelcomeDlg",
}

SCHEMA = {
    "Dialog": (["Dialog","HCentering","VCentering","Width","Height","Attributes","Title","Control_First","Control_Default","Control_Cancel"],
               ["s72","i2","i2","i2","i2","i4","L128","S50","S50","S50"], ["Dialog"]),
    "Control": (["Dialog_","Control","Type","X","Y","Width","Height","Attributes","Property","Text","Control_Next","Help"],
                ["s72","s50","s20","i2","i2","i2","i2","i4","S72","L0","S50","S50"], ["Dialog_","Control"]),
    "ControlEvent": (["Dialog_","Control_","Event","Argument","Condition","Ordering"],
                     ["s72","s50","s50","s255","S255","I2"], ["Dialog_","Control_","Event","Argument","Condition"]),
    "ControlCondition": (["Dialog_","Control_","Action","Condition"],
                         ["s72","s50","s50","s255"], ["Dialog_","Control_","Action","Condition"]),
    "EventMapping": (["Dialog_","Control_","Event","Attribute"],
                     ["s72","s50","s50","s50"], ["Dialog_","Control_","Event"]),
    "UIText": (["Key","Text"], ["s72","L0"], ["Key"]),
    "TextStyle": (["TextStyle","FaceName","Size","Color","StyleBits"],
                  ["s72","s32","i2","I4","I2"], ["TextStyle"]),
    "CheckBox": (["Property","Value"], ["s72","s64"], ["Property"]),
    "RadioButton": (["Property","Order","Value","X","Y","Width","Height","Text","Help"],
                    ["s72","i2","s64","i2","i2","i2","i2","L64","S50"], ["Property","Order"]),
    "ActionText": (["Action","Description","Template"], ["s72","L64","L128"], ["Action"]),
    "Error": (["Error","Message"], ["i2","L0"], ["Error"]),
    "CustomAction": (["Action","Type","Source","Target","ExtendedType"],
                     ["s72","i2","S72","S255","I4"], ["Action"]),
    "Binary": (["Name","Data"], ["s72","v0"], ["Name"]),
    "InstallUISequence": (["Action","Condition","Sequence"], ["s72","S255","I2"], ["Action"]),
    "AdminUISequence": (["Action","Condition","Sequence"], ["s72","S255","I2"], ["Action"]),
}

def local(tag): return tag.split("}")[-1]

def run(*args, **kw):
    print("+", " ".join(str(a) for a in args))
    subprocess.run(args, check=True, **kw)

def build_core():
    s = (REPO / "installer/Suzu.wxs").read_text()
    s = re.sub(r"<!--.*?-->", "", s, flags=re.S)
    s = re.sub(r"<\?ifndef.*?\?>\s*<\?define.*?\?>\s*<\?endif\?>", "", s, flags=re.S)
    s = re.sub(r"\s*<UIRef[^>]*/>", "", s)
    s = re.sub(r"\s*<WixVariable[^>]*/>", "", s)
    s = s.replace('<MediaTemplate EmbedCab="yes" />',
                  '<Media Id="1" Cabinet="cab1.cab" EmbedCab="yes" />')
    s = s.replace(' InstallPrivileges="limited"', "")
    license_rtf = (REPO / "installer/License.rtf").read_text().strip()
    props = f"""
    <Property Id="MSIINSTALLPERUSER" Value="1" />
    <Property Id="WixUI_Mode" Value="InstallDir" />
    <Property Id="DefaultUIFont" Value="WixUI_Font_Normal" />
    <Property Id="ARPNOMODIFY" Value="1" />
    <Property Id="ErrorDialog" Value="ErrorDlg" />
    <Property Id="WixUIRMOption" Value="UseRM" />
    <Property Id="LicenseText" Value="{xu.escape(license_rtf, {chr(34): '&quot;'})}" />
"""
    s = s.replace('<Property Id="ARPHELPLINK"', props + '    <Property Id="ARPHELPLINK"')
    wxs = WORK / "Suzu-wixl.wxs"
    wxs.write_text(s)
    core = WORK / "core.msi"
    run("wixl", "-a", "x64", "-D", f"SuzuExe={EXE}", "-o", str(core), str(wxs))
    return core

def ensure_wix311():
    dll = WIX311 / "WixUIExtension.dll"
    if dll.exists():
        return
    import urllib.request, zipfile
    WORK.mkdir(parents=True, exist_ok=True)
    archive = WORK / "wix311-binaries.zip"
    print("downloading WiX 3.11 binaries for WixUIExtension library")
    urllib.request.urlretrieve(
        "https://github.com/wixtoolset/wix3/releases/download/wix311rtm/wix311-binaries.zip",
        archive)
    with zipfile.ZipFile(archive) as z:
        z.extract("WixUIExtension.dll", WIX311)

def load_library():
    ensure_wix311()
    data = (WIX311 / "WixUIExtension.dll").read_bytes()
    start = data.find(b"<wixLibrary")
    end = data.find(b"</wixLibrary>") + len(b"</wixLibrary>")
    root = ET.fromstring(data[start:end])
    # en-us localization
    loc = {}
    for el in root:
        if local(el.tag) == "WixLocalization" and el.get("Culture") == "en-us":
            for st in el:
                loc[st.get("Id")] = st.text or ""
    return root, loc, data

def resolve(value, loc):
    if value is None:
        return None
    def loc_sub(m):
        return loc.get(m.group(1), m.group(0))
    value = re.sub(r"!\(loc\.([A-Za-z0-9_]+)\)", loc_sub, value)
    # !(wix.Var=Default) -> Default ; !(wix.Var) -> 1 for support flags
    value = re.sub(r"!\(wix\.[A-Za-z0-9_]+=([^)]*)\)", r"\1", value)
    value = re.sub(r"!\(wix\.[A-Za-z0-9_]+\)", "1", value)
    return value

def collect_tables(root, loc):
    tables = {name: {} for name in SCHEMA}  # key tuple -> row
    conflicts = []

    def add(name, row):
        cols, _, keys = SCHEMA[name]
        row = (row + [None] * len(cols))[:len(cols)]
        row = [resolve(v, loc) for v in row]
        key = tuple(row[cols.index(k)] for k in keys)
        if key in tables[name] and tables[name][key] != row:
            conflicts.append((name, key, tables[name][key], row))
        tables[name][key] = row

    for sec in root:
        if local(sec.tag) != "section":
            continue
        sec_tables = {t.get("name"): t for t in sec}
        wixui_rows = []
        if "WixUI" in sec_tables:
            wixui_rows = [[f.text for f in r][0] for r in sec_tables["WixUI"]]
        is_installdir_set = wixui_rows == ["WixUI_InstallDir"]
        is_common = wixui_rows == ["WixUI_Common"]
        is_error_text = wixui_rows == ["WixUI_ErrorProgressText"]
        is_other_set = bool(wixui_rows) and not (is_installdir_set or is_common or is_error_text)
        if is_other_set:
            continue
        for name, tbl in sec_tables.items():
            if name not in SCHEMA or name in ("InstallUISequence", "AdminUISequence"):
                continue
            for r in tbl:
                row = [f.text for f in r]
                if name in ("Dialog", "Control", "ControlEvent", "ControlCondition", "EventMapping"):
                    if row[0] not in DIALOGS:
                        continue
                if name == "RadioButton" and row[0] != "WixUIRMOption":
                    continue
                if name == "Binary":
                    continue  # handled with extracted streams
                add(name, row)
    return tables, conflicts

def extract_binaries(data):
    off = data.find(b"MSCF")
    size = struct.unpack("<I", data[off+8:off+12])[0]
    cab = WORK / "wixui.cab"
    cab.write_bytes(data[off:off+size])
    outdir = WORK / "cab"
    outdir.mkdir(exist_ok=True)
    run("cabextract", "-d", str(outdir), str(cab), stdout=subprocess.DEVNULL)
    # Cabinet order matches Binary table order in the library.
    names = ["WixUI_Bmp_Banner", "WixUI_Bmp_Dialog", "WixUI_Ico_Exclam",
             "WixUI_Ico_Info", "WixUI_Bmp_New", "WixUI_Bmp_Up", "WixUIWixca"]
    bindir = WORK / "Binary"
    bindir.mkdir(exist_ok=True)
    for i, name in enumerate(names):
        shutil.copy(outdir / str(i), bindir / name)
    return names

def export_rows(msi, table):
    out = subprocess.run(["msiinfo", "export", str(msi), table],
                         capture_output=True, text=True)
    if out.returncode != 0:
        return []
    lines = out.stdout.splitlines()
    return [line.split("\t") for line in lines[3:] if line]

def write_idt(name, rows):
    cols, types, keys = SCHEMA[name]
    path = WORK / f"{name}.idt"
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        f.write("\t".join(cols) + "\n")
        f.write("\t".join(types) + "\n")
        f.write("\t".join([name] + keys) + "\n")
        for row in rows:
            cells = ["" if v is None else str(v).replace("\t", " ").replace("\r", "").replace("\n", "\\n") for v in row]
            f.write("\t".join(cells) + "\n")
    return path

def main():
    WORK.mkdir(parents=True, exist_ok=True)
    core = build_core()
    root, loc, dll = load_library()
    tables, conflicts = collect_tables(root, loc)
    for name, key, old, new in conflicts:
        print(f"CONFLICT {name} {key}:\n  kept {new}\n  over {old}")
    binary_names = extract_binaries(dll)
    tables["Binary"] = {(n,): [n, n] for n in binary_names}

    # Merge ActionText/Error/CustomAction with whatever wixl generated.
    for name in ("ActionText", "Error", "CustomAction"):
        cols, _, keys = SCHEMA[name]
        for row in export_rows(core, name):
            row = (row + [None] * len(cols))[:len(cols)]
            key = tuple(row[cols.index(k)] for k in keys)
            tables[name].setdefault(key, row)

    # Sequences: keep wixl actions, add wizard dialogs.
    # No PrepareDlg: it flashed as a blank black window before the
    # wizard on the test laptop (recorded 2026-12-27). Costing for a
    # one-file package is instant, so WelcomeDlg is the first window.
    dialog_seq = [
        ("WelcomeDlg", "NOT Installed OR PATCH", 1240),
        ("MaintenanceWelcomeDlg", "Installed AND NOT RESUME AND NOT Preselected AND NOT PATCH", 1250),
        ("ResumeDlg", "Installed AND (RESUME OR Preselected)", 1260),
        ("ProgressDlg", None, 1290),
        ("ExitDialog", None, -1),
        ("UserExit", None, -2),
        ("FatalError", None, -3),
    ]
    for seq_name in ("InstallUISequence", "AdminUISequence"):
        rows = {}
        for row in export_rows(core, seq_name):
            rows[row[0]] = (row + [None, None])[:3]
        for action, cond, seq in dialog_seq:
            if seq_name == "AdminUISequence" and action in ("WelcomeDlg", "MaintenanceWelcomeDlg", "ResumeDlg"):
                continue
            rows[action] = [action, cond, str(seq)]
        tables[seq_name] = {(r[0],): r for r in rows.values()}

    shutil.copy(core, OUT)
    for name in SCHEMA:
        rows = sorted(tables[name].values(), key=lambda r: [str(v) for v in r])
        if not rows:
            print(f"skip empty {name}")
            continue
        idt = write_idt(name, rows)
        run("msibuild", str(OUT), "-i", str(idt), cwd=WORK)
        print(f"{name}: {len(rows)} rows")
    print("built", OUT, OUT.stat().st_size)

if __name__ == "__main__":
    main()
