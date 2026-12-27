"""Stage `archive_basic`: the same as `archive` with the tier `basic`."""
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import archive

if __name__ == "__main__":
    for path in sys.argv[1:]:
        archive.main(path, tier="basic")
