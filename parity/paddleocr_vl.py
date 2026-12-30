"""Stage `paddleocr_vl`: each step of the tier `paddleocr-vl` for each page, with kept
results of both models (see `paddleocr_vl_reference.py`): the picture of the page, regions, those that are kept, blocks with their
pictures, questions, what the answers become, and the Markdown."""
import json, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import paddleocr_vl_reference as reference
import pypdfium2


def main(path):
    pages = []
    with pypdfium2.PdfDocument(path) as document:
        for index in range(min(len(document), int(os.environ.get("PAGES", "1000000")))):
            image = document[index].render(scale=200 / 72).to_pil().convert("RGB")
            seen = reference.read(image)
            questions = [{name: q[name] for name in ("prompt", "size", "image")} for q in seen.questions]
            # tables are asked about at the same time as the rest
            questions.sort(key=lambda question: question["prompt"] == "Table Recognition:")
            for step, value in [
                ("drawn", seen.drawn), ("regions", seen.regions), ("kept", seen.kept),
                ("blocks", seen.blocks), ("questions", questions), ("read", seen.read), ("pictures", seen.pictures),
            ]:
                print(json.dumps({"file": path, "page": index, "step": step, "value": value}, ensure_ascii=False))
            pages.append(seen.markdown)
    print(json.dumps({"file": path, "markdown": "\n\n".join(pages)}, ensure_ascii=False))


if __name__ == "__main__":
    for path in sys.argv[1:]:
        main(path)
