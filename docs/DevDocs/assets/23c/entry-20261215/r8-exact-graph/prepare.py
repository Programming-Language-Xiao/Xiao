"""Prepare or clean the isolated WSL R8 exact-graph candidate."""

import subprocess
import sys

from framework import prepare

if __name__ == "__main__":
    try:
        prepare.main()
    except (OSError, ValueError, subprocess.SubprocessError) as error:
        sys.exit(f"prepare: {error}")
