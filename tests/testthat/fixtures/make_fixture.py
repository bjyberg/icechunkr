# /// script
# requires-python = ">=3.11"
# dependencies = ["icechunk==2.3.1", "zarr>=3", "numpy"]
# ///
# Regenerates tests/testthat/fixtures/test-repo. Run with:  uv run make_fixture.py
import shutil
from pathlib import Path

import icechunk
import numpy as np
import zarr

out = Path(__file__).parent / "test-repo"
shutil.rmtree(out, ignore_errors=True)

repo = icechunk.Repository.create(icechunk.local_filesystem_storage(str(out)))

s = repo.writable_session("main")
arr = zarr.create_array(s.store, name="temp", shape=(4, 4), chunks=(2, 2), dtype="f4")
arr[:] = np.arange(16, dtype="f4").reshape(4, 4)
snap = s.commit("add temp")
repo.create_tag("v1", snap)

s = repo.writable_session("main")
zarr.open_group(s.store, mode="r+").attrs["title"] = "icechunkr test fixture"
s.commit("add attrs")

repo.create_branch("dev", snap)
print("branches", sorted(repo.list_branches()), "tags", sorted(repo.list_tags()))
