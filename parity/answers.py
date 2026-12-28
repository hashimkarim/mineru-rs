"""Keeps the answers of the model that reads parts of pages, so that Python and
the port get the same answer to the same question, and all but the model can be
compared line by line. The answers are in `$MINERU_RS_DATA/answers`, by a digest
of the question: its prompt, and the size and pixels of its picture.

Pictures in tables are covered with codes, which Python draws by lot. Here they
come in the order in which the port has them, and the digest is of the picture
with empty covers, as the letters on them are not drawn alike."""
import asyncio, functools, hashlib, json, os, threading
import mineru_llama_cpp
from mineru_vl_utils import mineru_client
from mineru_vl_utils.post_process import table_image_processor as covers
from mineru_vl_utils.vlm_client.base_client import RequestError
from mineru_vl_utils.vlm_client.llama_cpp_engine_client import LlamaCppEngineVlmClient
from PIL import ImageDraw

FOLDER = os.path.join(os.environ["MINERU_RS_DATA"], "answers")
LETTERS = "ACDGHKTWXYZ2345678"
state = threading.local()
plain = {}


def digest(image):
    image = image.convert("RGB")
    return hashlib.sha256(b"%dx%d\n" % image.size + image.tobytes()).hexdigest()


def code(length=4):
    rest = (state.count * 7919 + 40961) % len(LETTERS) ** 4
    state.count += 1
    out = ""
    for _ in range(4):
        out += LETTERS[rest % len(LETTERS)]
        rest //= len(LETTERS)
    return out


def write(draw, *args, original=ImageDraw.ImageDraw.text, **more):
    if not getattr(state, "empty", False):
        return original(draw, *args, **more)


def cover(*args, original=covers.mask_and_encode_table_image):
    state.count, state.empty = 0, True
    empty = original(*args)[0]
    state.count, state.empty = 0, False
    image, tokens = original(*args)
    fit = functools.partial(mineru_client.MinerUClientHelper.resize_by_need, sizes)
    plain[digest(fit(image))] = digest(fit(empty))
    return image, tokens


class sizes:
    """The limits of the client, which MinerU leaves as they are."""

    max_image_edge_ratio = 50
    min_image_edge = 28


class Engine(mineru_llama_cpp.Engine):
    """Loads the model only for a question without an answer."""

    def __init__(self, *args, **more):
        self.make, self.lock, self.engine = functools.partial(real, *args, **more), threading.Lock(), None

    def generate(self, *args):
        with self.lock:
            self.engine = self.engine or self.make()
        return self.engine.generate(*args)

    def check_health(self):
        pass

    def close(self):
        if self.engine:
            self.engine.close()

    __del__ = close


def predict(self, image, prompt="", sampling_params=None, priority=None, original=LlamaCppEngineVlmClient.predict):
    seen = digest(image)
    key = hashlib.sha256(f"{prompt}\n{plain.get(seen, seen)}".encode()).hexdigest()
    path = os.path.join(FOLDER, key[:2], key + ".json")
    if not os.path.exists(path):
        sampling = self.build_llama_cpp_sampling_params(sampling_params)
        found = {"prompt": prompt, "sampling": {k: v for k, v in vars(sampling).items() if v is not None}}
        try:
            found["answer"] = original(self, image, prompt, sampling_params, priority)
        except RequestError as error:
            found["error"] = str(error)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        own = f"{path}.{os.getpid()}.{threading.get_ident()}"
        with open(own, "w", encoding="utf-8") as new:
            json.dump(found, new, ensure_ascii=False)
        os.replace(own, path)
    with open(path, encoding="utf-8") as file:
        found = json.load(file)
    if "error" in found:
        raise RequestError(found["error"])
    return found["answer"]


async def predict_later(self, image, prompt="", sampling_params=None, priority=None):
    return await asyncio.to_thread(predict, self, image, prompt, sampling_params, priority)


real = Engine.__mro__[1]
if mineru_llama_cpp.Engine is real:
    mineru_llama_cpp.Engine = Engine
    covers._generate_uid = code
    ImageDraw.ImageDraw.text = write
    mineru_client.mask_and_encode_table_image = cover
    LlamaCppEngineVlmClient.predict = predict
    LlamaCppEngineVlmClient.aio_predict = predict_later
