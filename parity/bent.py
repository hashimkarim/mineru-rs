"""Stage `bent`: lines cut out by the outlines that a detector may give; the
file has an image size and an outline in each line."""
import hashlib, json, sys
import numpy as np
from mineru.model.ocr.seal_crop import CropByPolys, SortPolyBoxes


def image(w, h):
    y, x = np.mgrid[:h, :w]
    return np.stack([(x * 7 + y * 13) % 256, (x * y // 5) % 256, (x * x // 9 + y * 3) % 256], axis=2).astype(np.uint8)


def main(path):
    cutter = CropByPolys(det_box_type="poly")
    for line in open(path, encoding="utf-8"):
        w, h, outlines = json.loads(line)
        outlines = SortPolyBoxes()([np.array(o) for o in outlines])
        crops = []
        for crop in cutter(image(w, h), outlines):
            if crop is None or crop.size == 0:
                crops.append(None)
            else:
                crops.append([crop.shape[1], crop.shape[0], hashlib.sha256(crop.tobytes()).hexdigest()[:16]])
        print(json.dumps({"outlines": [o.tolist() for o in outlines], "crops": crops}))


if __name__ == "__main__":
    for path in sys.argv[1:]:
        main(path)
