#!/usr/bin/env python3
"""Whether the workbooks in a folder print as a sheet of paper should be read.

    tools/prints.py setup <folder>            each sheet: frozen headings, the same rows on every page, one page wide
    tools/prints.py cells <before> <after>    the same workbooks in two folders hold the same cells
    tools/prints.py pages <folder>            each workbook's PDF beside it: every page has headings and a footer

It knows nothing of this program: a sheet's heading row is the last of the rows frozen on it. Needs openpyxl; `pages` needs
pdftotext. demos/printing.sh runs it.
"""
import glob
import os
import re
import subprocess
import sys

import openpyxl

JOB = "Sample whole house (not a real job)"


def books(folder):
    found = sorted(glob.glob(os.path.join(folder, "*.xlsx")))
    if not found:
        sys.exit(f"FAIL: no workbook in {folder}")
    return found


def called(path):
    return os.path.basename(path)[: -len(".xlsx")]


def frozen(sheet):
    """How many rows are frozen at the top; none is 0."""
    return int(re.sub(r"\D", "", sheet.freeze_panes)) - 1 if sheet.freeze_panes else 0


def setup(folder):
    wrong = []
    sheets = 0
    for path in books(folder):
        for ws in openpyxl.load_workbook(path):
            sheets += 1
            rows, at = frozen(ws), f"{called(path)}, {ws.title}"
            if not rows:
                wrong.append(f"{at}: no heading is frozen")
            elif ws.print_title_rows != f"$1:${rows}":
                wrong.append(f"{at}: rows 1 to {rows} are frozen and {ws.print_title_rows} is on every page")
            if not (ws.sheet_properties.pageSetUpPr and ws.sheet_properties.pageSetUpPr.fitToPage and ws.page_setup.fitToHeight == 0):
                wrong.append(f"{at}: it is not one page wide")
            if ws.oddFooter.left.text != JOB or not re.fullmatch(r"page &(\[Page\]|P) of &(\[Pages\]|N)", ws.oddFooter.right.text or ""):
                wrong.append(f"{at}: the footer is {ws.oddFooter.left.text!r}, {ws.oddFooter.right.text!r}")
    if wrong:
        sys.exit("FAIL: " + f"{len(wrong)} wrong\n  " + "\n  ".join(wrong))
    print(f"    {sheets} sheets: headings frozen and on every page, one page wide, the job and the page in the footer")


def cells(before, after):
    total = 0
    if [called(b) for b in books(before)] != [called(b) for b in books(after)]:
        sys.exit("FAIL: the two folders do not hold the same workbooks")
    for old, new in zip(books(before), books(after)):
        for figures in (False, True):  # the formulas, then what each was written as coming to
            a, b = (openpyxl.load_workbook(p, data_only=figures) for p in (old, new))
            if a.sheetnames != b.sheetnames:
                sys.exit(f"FAIL: {called(old)}: its sheets are not the same")
            for name in a.sheetnames:
                held = [{c.coordinate: (c.data_type, c.value, c.number_format) for row in w[name].iter_rows() for c in row if c.value is not None} for w in (a, b)]
                if held[0] != held[1]:
                    sys.exit(f"FAIL: {called(old)}, {name}: a cell is not what it was")
                total += 0 if figures else len(held[0])
    print(f"    {total} cells, each the formula, the value and the format it was")


def pages(folder):
    squeezed = lambda s: re.sub(r"\s+", "", s)
    wrong = []
    for path in books(folder):
        pdf = path[: -len("xlsx")] + "pdf"
        text = subprocess.run(["pdftotext", "-layout", pdf, "-"], capture_output=True, text=True, check=True).stdout
        read = [squeezed(p) for p in text.split("\f")[:-1]]
        # The headings of each sheet, in the order the sheets lie. A page belongs to the first sheet whose headings are all on it.
        heads = []
        for ws in openpyxl.load_workbook(path):
            rows = frozen(ws) or 1
            heads.append([squeezed(str(c.value)) for c in ws[rows] if c.value is not None])
        without = [n for n, p in enumerate(read, 1) if not any(all(h in p for h in head) for head in heads)]
        unsigned = [n for n, p in enumerate(read, 1) if squeezed(JOB) not in p or f"page{n}of{len(read)}" not in p]
        print(f"    {called(path)}: {len(read)} pages; headings missing on {len(without)}; footer missing on {len(unsigned)}")
        if without or unsigned:
            wrong.append(called(path))
    if wrong:
        sys.exit("FAIL: pages with no headings or no footer in " + ", ".join(wrong))


if __name__ == "__main__":
    {"setup": setup, "cells": cells, "pages": pages}[sys.argv[1]](*sys.argv[2:])
