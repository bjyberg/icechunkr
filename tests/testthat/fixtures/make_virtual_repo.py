# /// script
# requires-python = ">=3.11"
# dependencies = ["icechunk==2.3.1", "zarr>=3", "numpy"]
# ///
# Makes a repo whose only chunk is a virtual reference into a local file.
# Usage: uv run make_virtual_repo.py <dir>   -> writes <dir>/repo and <dir>/chunks.bin
import sys
from pathlib import Path

import icechunk
import numpy as np
import zarr

root = Path(sys.argv[1])
data = np.arange(4, dtype="<i4")
(root / "chunks.bin").write_bytes(data.tobytes())

prefix = root.as_uri() + "/"
config = icechunk.RepositoryConfig.default()
config.set_virtual_chunk_container(
    icechunk.VirtualChunkContainer(prefix, icechunk.local_filesystem_store(str(root)))
)
repo = icechunk.Repository.create(
    icechunk.local_filesystem_storage(str(root / "repo")),
    config=config,
    authorize_virtual_chunk_access={prefix: icechunk.credentials.LocalFileSystemAccess},
)
repo.save_config()
s = repo.writable_session("main")
zarr.create_array(s.store, name="v", shape=(4,), chunks=(4,), dtype="<i4", compressors=None)
s.store.set_virtual_ref("v/c/0", prefix + "chunks.bin", offset=0, length=16)
s.commit("virtual chunk")
print(prefix)
