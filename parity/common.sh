# What the parity scripts share. Source it from a script in this folder.
#
# A check passes only if the port and Python both ran to their end, and wrote
# the same lines.
set -uo pipefail
here=$(realpath "$(dirname "${BASH_SOURCE[0]}")")
source "$here/../env.sh"
D=$MINERU_RS_DATA
B=$MINERU_RS_CORPORA
PY=$D/envs/mineru/bin/python
# The folder with the port's programs. The self-test puts broken ones there.
PROGRAMS=${PARITY_PROGRAMS:-$CARGO_TARGET_DIR/release}
STAGES=$D/stages
export MODELS=$D/mineru-home/models/MinerU-4.5_models_onnx
export PYTHONHASHSEED=0 MINERU_MODEL_ONNX_DEVICE=cpu

corpus() { # name: its files, one per line
  case $1 in
    upstream-tables) find "$D/made/$1" -name "*.jsonl" ;; # see parity/upstream
    latex | formulas) find "$D/made/$1" -name "*.jsonl" ;; # see parity/make_latex.py
    letters) find "$D/made/$1" -name "*.jsonl" ;; # see parity/make_letters.py
    answers) find "$D/made/$1" -name "*.jsonl" ;; # see parity/make_answers.py
    tokens) find "$D/made/$1" -name "*.jsonl" ;; # see parity/make_tokens.py
    words) find "$D/made/$1" -name "*.jsonl" ;; # see parity/make_words.py
    drawings) find "$D/made/$1" -name "*.[we]mf" ;; # see parity/make_drawings.py
    equations) find "$D/made/$1" -name "*.jsonl" ;; # see parity/make_equations.py
    bent) find "$D/made/$1" -name "*.jsonl" ;; # see parity/make_bent.py
    upstream-pdfs | seals) find "$D/made/$1" -name "*.pdf" ;; # see parity/make_seals.py
    images) find "$B/images" -type f ;;
    # Pillow reads some wrongly or not at all; parity/planes.py compares those.
    odd-images) comm -23 <(find "$B/odd-images" -type f | sort) <(corpus odd-planes) ;;
    odd-planes) find "$B/odd-images" -name '*-rgb16e*-planes.tif' -o -name '*-rgb8e[01]*-planes.tif' -o -name '*-rgb8e20-planes*.tif' -not -name 221-* -o -name 231-wide32f3p1c8.tif ;;
    long | long-mixed) find "$D/made/$1" -name "*.pdf" ;; # see parity/make_long.py
    made-images) find "$D/made/$1" -type f ;; # see parity/make_images.py
    csv) find "$D/files-src" "$D/made/csv" -name "*.[ct]sv" ;; # see parity/fetch_files.sh, parity/make_csv.py
    mhtml) find "$D/files-src" -name "*.mht*" ;;
    # Python does not finish this one: a property claims to have billions of items.
    ppt) find "$D/files-src" -name "*.$1" -type f -not -name cf5f6fde99a8b3ea5a4946c258b7abad6f30b0c5.ppt ;;
    doc | xls | rtf | odt | ods | odp | ofd) find "$D/files-src" -name "*.$1" -type f ;;
    # Python needs more than 18 GB for this file, which is made to do that.
    xlsx) find "$D/files-src" "$B/office/$1" -name "*.$1" -type f -not -name poc-shared-strings.xlsx ;;
    docx | pptx | epub) find "$D/files-src" "$B/office/$1" -name "*.$1" -type f ;;
    sheets) find "$B/sheets" -name '*.xlsx' ;;
    packages) find "$B/packages" -name '*.epub' ;;
    html) find "$D/files-src" "$B/html" -name '*.html' -type f ;;
    made-xlsx) find "$D/made/$1" -type f ;; # see parity/make_xlsx.py
    entities) find "$D/made/$1" -type f ;; # see parity/make_entities.py
    made-pptx) find "$D/made/$1" -type f ;; # see parity/make_pptx.py
    made-odf) find "$D/made/$1" -type f ;; # see parity/make_odf.py
    made-rtf) find "$D/made/$1" -type f ;; # see parity/make_rtf.py
    made-xls) find "$D/made/$1" -type f ;; # see parity/make_xls.py
    made-doc) find "$D/made/$1" -type f ;; # see parity/make_doc.py
    made-ppt) find "$D/made/$1" -type f ;; # see parity/make_ppt.py
    made-ofd) find "$D/made/$1" -type f ;; # see parity/make_ofd.py
    made-html) find "$D/made/$1" -type f ;; # see parity/make_html.py
    made-wire) find "$D/made/$1" -type f ;; # see parity/make_wire.py
    made-svg) find "$D/made/$1" -name "*.html" ;; # see parity/make_svg.py
    made-mhtml) find "$D/made/$1" -type f ;; # see parity/make_mhtml.py
    # What Python wrote for the files of another corpus with the tier `flash` or `basic`.
    from-basic-*) find "$STAGES/ref/basic/${1#from-basic-}" -name '*.jsonl' ;;
    from-*) find "$STAGES/ref/flash/${1#from-}" -name '*.jsonl' ;;
    changing) cat "$D/made/$1.txt" ;; # files whose letters depend on what PDFium measured before
    scripts) find "$D/files-src/$1" -name "*.pdf" ;; # articles of Wikipedia in 14 scripts
    damaged | damaged-small) find "$D/made/$1" -type f ;; # see parity/make_damaged.py
    documents | documents-new) find "$D/made/$1" -name '*.jsonl' ;; # see parity/make_documents.py
    web | weasy) find "$B/$1" -name '*.html' ;;
    broken-zips) find "$B/$1" -type f ;;
    olmocr) find "$B/olmocr/pdfs" -name '*.pdf' ;;
    *) find "$B/$1" -name '*.pdf' ;;
  esac | sort
}
