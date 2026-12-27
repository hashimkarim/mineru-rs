// The one operation of Clipper that this project uses, callable from Rust.
#include "clipper.hpp"
#include <cstdint>

using namespace ClipperLib;

// Grows the closed polygon `points` (`count` pairs of x and y) by `delta` with
// round corners. Calls `each` with every resulting polygon in order.
extern "C" void clipper_grow(const int64_t *points, size_t count, double delta,
                             void (*each)(void *, const int64_t *, size_t), void *target) {
    try {
        Path path;
        path.reserve(count);
        for (size_t i = 0; i < count; ++i) path.push_back(IntPoint(points[2 * i], points[2 * i + 1]));
        ClipperOffset offset;
        offset.AddPath(path, jtRound, etClosedPolygon);
        Paths solution;
        offset.Execute(solution, delta);
        for (const Path &found : solution) {
            std::vector<int64_t> flat;
            for (const IntPoint &p : found) {
                flat.push_back(p.X);
                flat.push_back(p.Y);
            }
            each(target, flat.data(), found.size());
        }
    } catch (...) {
        // Coordinates out of range: no result.
    }
}
