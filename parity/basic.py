"""Stage `basic`: what the program writes for a file with the tier `basic`:
the Markdown with its pictures, and the middle JSON."""
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import flash


def main(path):
    flash.main(path, tier="basic")


if __name__ == "__main__":
    for path in sys.argv[1:]:
        main(path)
