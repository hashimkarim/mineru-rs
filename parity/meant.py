"""Which answers are meant to be errors.

Two servers that refuse the same request are equal, also when the request was meant to
work and only the script is wrong. So each script names what has to end with an error, in
`parity/errors/<script>.txt`: a line has the error, a tab, and the request. An error on
Python's side that is not listed is a failure, and so is one that is listed and did not
come. MEANT=write writes the lists; look at every line of `git diff parity/errors` then. With MEANT=none
no error is meant, for `parity/selftest.sh`."""
import collections, os
from pathlib import Path

LISTS = Path(__file__).resolve().parent / "errors"


def fault(status, value):
    """What is wrong in an answer over HTTP, or "" if it is as one that works."""
    if status >= 400:
        error = value.get("error") if isinstance(value, dict) else None
        code = error.get("code") if isinstance(error, dict) else None
        return f"{status} {code}" if code else str(status)
    states = value.get("files") if isinstance(value, dict) and isinstance(value.get("files"), list) else [value]
    codes = [(state.get("error") or {}).get("code") if isinstance(state.get("error"), dict) else state.get("error_code")
             for state in states if isinstance(state, dict) and state.get("status") == "failed"]
    return "failed " + " ".join(map(str, codes)) if codes else ""


class Meant:
    def __init__(self, script):
        self.path = LISTS / f"{script}.txt"
        self.counts, self.found = collections.Counter(), []

    def note(self, what, error):
        """`what` names the request; it may come again, and end in another way then."""
        what = " ".join(str(what).split())
        self.counts[what] += 1
        if error:
            number = self.counts[what]
            self.found.append(f"{error}\t{what}" + (f" (time {number})" if number > 1 else ""))

    def finish(self):
        """How many answers did not end as they were meant to."""
        if os.environ.get("MEANT") == "write":
            self.path.parent.mkdir(exist_ok=True)
            self.path.write_text("".join(f"{line}\n" for line in self.found))
        is_used = os.environ.get("MEANT") != "none" and self.path.exists()
        listed = self.path.read_text().splitlines() if is_used else []
        wrong = [f"an error on both sides that is not meant: {line}" for line in self.found if line not in set(listed)]
        wrong += [f"no such error, though it is meant: {line}" for line in listed if line not in set(self.found)]
        for line in wrong[:40]:
            print("NOT MEANT", line.replace("\t", "  "))
        print(f"{len(self.found)} of {self.counts.total()} answers are errors, {len(wrong)} of them other than meant")
        return len(wrong)
