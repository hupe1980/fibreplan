"""Runs every ```py example of the Python page and the package's README, on the test plans.

    target/python/bin/python tools/python-doctest.py
"""

import os
import re
import shutil
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
BLOCK = re.compile(r"^```py\n(.*?)^```", re.S | re.M)
# The names the examples use for a plan, and the test plan that stands for it.
PLANS = {"netzplan.zip": "plan-6.0.zip", "phase-2.zip": "plan-6.0.zip"}

count = 0
with tempfile.TemporaryDirectory() as folder:
    for name, plan in PLANS.items():
        shutil.copy(ROOT / "tests/data" / plan, Path(folder) / name)
    os.chdir(folder)
    for page in (ROOT / "site/content/docs/python.md", ROOT / "python/README.md"):
        for i, code in enumerate(BLOCK.findall(page.read_text(encoding="utf-8")), start=1):
            try:
                exec(compile(code, f"{page.name} example {i}", "exec"), {})
            except Exception as e:
                sys.exit(f"{page.relative_to(ROOT)} example {i}: {type(e).__name__}: {e}")
            count += 1
    os.chdir(ROOT)
print(f"{count} Python examples ran")
