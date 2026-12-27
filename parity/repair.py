"""Stage `repair`: stage `pages` with the lines that lack characters read from
the picture of the page. Files without such lines are left out."""
import os, sys
os.environ["TQDM_DISABLE"] = "1"
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import pages


def main(path):
    pages.main(path, repair=True)


if __name__ == "__main__":
    for path in sys.argv[1:]:
        main(path)
