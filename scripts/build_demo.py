#!/usr/bin/env python3
"""Build the WebAssembly package and JavaScript bundle for the web demo."""

import argparse
import shutil
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--release", action="store_true", help="build optimized WebAssembly"
    )
    args = parser.parse_args()
    profile = "--release" if args.release else "--dev"

    # Resolve npm explicitly so Windows can find the npm.cmd launcher on PATH.
    npm = shutil.which("npm") or "npm"
    try:
        subprocess.run(  # noqa: S603 -- fixed argv; shell execution is not used
            [  # noqa: S607 -- resolve toolchain executables through PATH portably
                "wasm-pack",
                "build",
                "web",
                "--target",
                "web",
                profile,
                "--out-dir",
                "../site/pkg",
            ],
            cwd=ROOT,
            check=True,
        )
        subprocess.run(  # noqa: S603 -- fixed argv; shell execution is not used
            [npm, "run", "build"], cwd=ROOT, check=True
        )
    except subprocess.CalledProcessError as error:
        return error.returncode
    except OSError as error:
        parser.exit(1, f"Could not build the web demo: {error}\n")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
