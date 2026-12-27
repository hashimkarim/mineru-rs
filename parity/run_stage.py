"""run_stage.py STAGE OUTPUT-FOLDER FILE...: runs a stage's script once per
file in one process, and writes what it prints for each. A file whose run fails
gets no result, only a log."""
import contextlib, hashlib, io, os, runpy, sys, traceback

here = os.path.dirname(os.path.abspath(__file__))
stage, folder, files = sys.argv[1], sys.argv[2], sys.argv[3:]
script = os.path.join(here, stage + ".py")
for file in files:
    out = os.path.join(folder, hashlib.md5(file.encode()).hexdigest()[:12] + ".jsonl")
    if os.path.exists(out):
        continue
    text = io.StringIO()
    try:
        sys.argv = [script, file]
        with contextlib.redirect_stdout(text):
            runpy.run_path(script, run_name="__main__")
    except (Exception, SystemExit):
        with open(out + ".log", "w") as log:
            traceback.print_exc(file=log)
        print("python stopped:", file)
        continue
    with open(out + ".new", "w", encoding="utf-8") as new:
        new.write(text.getvalue())
    os.replace(out + ".new", out)
