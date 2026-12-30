"""PaddleOCR's pipeline PaddleOCR-VL 1.8, made to show what each step gives.
Runs in PaddleOCR's own environment (`$MINERU_RS_PADDLE/env`).

What its two models give is kept under `$MINERU_RS_DATA/paddle`, so that the port
can be given the same: `raw` has the layout model's numbers by a digest of what
it saw, `answers` those of the reading model by a digest of the question. A
question without an answer goes to the server `$MINERU_RS_ASK`, if there is one."""
import base64, concurrent.futures, hashlib, io, json, os, threading, types

KEPT = os.path.join(os.environ["MINERU_RS_DATA"], "paddle")
SERVER = os.environ.get("MINERU_RS_ASK", "")
REFERENCE = os.environ["MINERU_RS_PADDLE"]
os.environ.update(
    HF_HOME=f"{REFERENCE}/home/hf", PADDLE_PDX_CACHE_HOME=f"{REFERENCE}/home/pdx", HOME=os.environ["TMPDIR"],
    PADDLE_PDX_MODEL_SOURCE="huggingface", PADDLE_PDX_DISABLE_MODEL_SOURCE_CHECK="True", HF_HUB_OFFLINE="1",
)
os.environ.setdefault("OMP_NUM_THREADS", "4")

import numpy as np
from paddleocr import PaddleOCRVL
from paddlex.inference.models.common.genai import GenAIClient
from paddlex.inference.models.layout_analysis.predictor import LayoutAnalysisRunnerPredictor
from paddlex.inference.pipelines.paddleocr_vl import pipeline as steps
from PIL import Image

seen = types.SimpleNamespace()
asking = concurrent.futures.ThreadPoolExecutor(4)


def digest(image):
    """Of the size and the RGB pixels of a picture in BGR."""
    h, w = image.shape[:2]
    return hashlib.sha256(b"%dx%d\n" % (w, h) + image[:, :, ::-1].tobytes()).hexdigest()


def keep(path, value):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    own = f"{path}.{os.getpid()}.{threading.get_ident()}"
    with open(own, "w", encoding="utf-8") as new:
        json.dump(value, new, ensure_ascii=False)
    os.replace(own, path)


def place(folder, key):
    return os.path.join(KEPT, folder, key[:2], key + ".json")


def formatted(self, outputs, original=LayoutAnalysisRunnerPredictor._format_output):
    """Keeps all rows, and how those that may count stand to each other."""
    rows, _, queries, relative, successor = outputs[:5]
    asked = sorted(set(queries[0][rows[:, 1] > 0.25].tolist()))
    among = np.ix_(asked, asked)
    seen.raw = {
        "rows": rows.tolist(), "queries": queries[0][: len(rows)].tolist(), "count": int(relative.shape[1]), "asked": asked,
        "relative": relative[0][among].tolist(), "successor": successor[0][among].tolist(),
    }
    return original(self, outputs)


def region(box):
    return {"label": box["label"], "score": box["score"], "box": box["coordinate"], "quad": box["quad"]}


def filtered(found, mode, original=steps.filter_overlap_boxes):
    seen.regions = [region(box) for box in found["boxes"]]
    kept = original(found, mode)
    seen.kept = [region(box) for box in kept["boxes"]]
    return kept


def merged(blocks, *args, original=steps.merge_blocks, **more):
    out = original(blocks, *args, **more)
    seen.blocks = [
        {"label": b["label"], "box": b["box"], "group": b.get("group_id"), "image": None if b["img"] is None else digest(b["img"])}
        for b in out
    ]
    return out


def answer(question, original):
    path = place("answers", question["key"])
    if not os.path.exists(path):
        if not SERVER:
            raise RuntimeError(f"no answer to {question['prompt']} {question['key']}")
        reply = original()
        choice = reply.choices[0]
        keep(path, {**question, "answer": choice.message.content, "ending": choice.finish_reason})
    with open(path, encoding="utf-8") as file:
        text = json.load(file)["answer"]
    message = types.SimpleNamespace(content=text)
    return types.SimpleNamespace(choices=[types.SimpleNamespace(message=message)])


def complete(self, messages, *, return_future=False, original=GenAIClient.create_chat_completion, **more):
    assert return_future and [m["role"] for m in messages] == ["user"]
    picture, text = messages[0]["content"]
    picture = base64.b64decode(picture["image_url"]["url"].removeprefix("data:image/png;base64,"))
    image = np.asarray(Image.open(io.BytesIO(picture)).convert("RGB"))[:, :, ::-1]
    sampling = {name: value for name, value in more.items() if name != "timeout"}
    own = digest(image)
    key = hashlib.sha256(f"{text['text']}\n{own}".encode()).hexdigest()
    question = {"key": key, "prompt": text["text"], "size": [image.shape[1], image.shape[0]], "image": own, "sampling": sampling}
    seen.questions.append(question)
    return asking.submit(answer, question, lambda: original(self, messages, return_future=False, **more))


LayoutAnalysisRunnerPredictor._format_output = formatted
steps.filter_overlap_boxes = filtered
steps.merge_blocks = merged
GenAIClient.create_chat_completion = complete

pipeline = PaddleOCRVL(
    pipeline_version="v1.8", device="cpu", vl_rec_backend="llama-cpp-server",
    vl_rec_server_url=SERVER or "http://127.0.0.1:9/v1", vl_rec_api_model_name="PaddleOCR-VL-1.8-0.9B",
)


def read(image):
    """What each step gives for the picture of a page in RGB."""
    vars(seen).clear()
    seen.raw, seen.questions, seen.regions, seen.kept, seen.blocks = None, [], [], [], []
    page = np.asarray(image.convert("RGB"))[:, :, ::-1].copy()
    [result] = pipeline.predict(page)
    drawn = digest(page)
    if seen.raw:
        keep(place("raw", drawn), seen.raw)
    seen.drawn = {"size": list(image.size), "digest": drawn}
    seen.read = [
        {"label": b.label, "box": b.bbox, "content": b.content, "image": b.image and b.image["path"]}
        for b in result["parsing_res_list"]
    ]
    markdown = result._to_markdown()
    seen.markdown = markdown["markdown_texts"]
    seen.pictures = {path: digest(np.asarray(own.convert("RGB"))[:, :, ::-1]) for path, own in markdown["markdown_images"].items()}
    return seen
