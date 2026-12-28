"""Stage `high`: what the program writes for a file with the tier `standard`,
with kept answers of the model."""
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import answers, flash


def main(path):
    flash.main(path, tier="standard")


if __name__ == "__main__":
    for path in sys.argv[1:]:
        main(path)
