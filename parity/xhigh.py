"""Stage `xhigh`: what the program writes for a file with the tier `advanced`,
with kept answers of the model."""
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import answers, flash


def main(path):
    flash.main(path, tier="advanced")


if __name__ == "__main__":
    for path in sys.argv[1:]:
        main(path)
