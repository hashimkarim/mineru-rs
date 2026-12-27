"""Writes crates/pyext/src/argsort_numpy.txt: checksums of NumPy's order."""

import numpy as np

for size in [*range(2, 70), 100, 127, 128, 129, 200, 255, 256, 257, 258, 273, 300, 511, 640, 1000, 2047, 5000, 20000]:
    for kinds in (2, 3, 7, 40, 1000):
        state, values = 12345, []
        for _ in range(size):
            state = (state * 1103515245 + 12345) % 2**31
            values.append((state >> 8) % kinds)
        order = np.argsort(np.array(values, dtype=np.float64))
        for dtype in (np.float32, np.int32, np.int64):
            assert (np.argsort(np.array(values, dtype=dtype)) == order).all(), (size, kinds, dtype)
        print(size, kinds, sum(i * int(p) for i, p in enumerate(order)) % 2**31)
