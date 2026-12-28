#!/usr/bin/env bash
# parity/fetch_files.sh: files for the comparison from the tests of other
# projects, into $MINERU_RS_DATA/files-src. They stay out of this repository.
mkdir -p "$MINERU_RS_DATA/files-src" && cd "$MINERU_RS_DATA/files-src" || exit 1
set -u
get() { # name url patterns...
  n=$1 u=$2; shift 2
  [[ -d $n ]] || git clone -q --depth 1 --filter=blob:none --no-checkout "$u" "$n"
  git -C "$n" sparse-checkout set --no-cone "$@" && git -C "$n" checkout -q && du -sh "$n"
}
get poi https://github.com/apache/poi /test-data/document/ /test-data/spreadsheet/ /test-data/slideshow/ /LICENSE
get tika https://github.com/apache/tika '*.doc' '*.xls' '*.ppt' '*.rtf' '*.odt' '*.ods' '*.odp' '*.csv' '*.tsv' '*.mht' '*.mhtml' '*.html' '*.docx' '*.pptx' '*.xlsx' '*.epub' '*.ofd' /LICENSE.txt
get ofdrw https://github.com/ofdrw/ofdrw '*.ofd' /LICENSE
get odftoolkit https://github.com/tdf/odftoolkit '*.odt' '*.ods' '*.odp' /LICENSE.txt
get csv-spectrum https://github.com/maxogden/csv-spectrum /csvs/ /LICENSE
get csvkit https://github.com/wireservice/csvkit /examples/ /COPYING
get pandoc https://github.com/jgm/pandoc '/test/**/*.rtf' '/test/**/*.odt' '/test/**/*.csv' '/test/**/*.html' /COPYRIGHT
get wpt https://github.com/web-platform-tests/wpt '*.mht' '*.mhtml' /LICENSE.md
