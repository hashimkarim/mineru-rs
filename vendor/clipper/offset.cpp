// The operations of Clipper that this project uses, callable from Rust.
#include "clipper.hpp"
#include <cstdint>

using namespace ClipperLib;

static Path path_of(const int64_t *points, size_t count) {
    Path path;
    path.reserve(count);
    for (size_t i = 0; i < count; ++i) path.push_back(IntPoint(points[2 * i], points[2 * i + 1]));
    return path;
}

// Grows the closed polygon `points` (`count` pairs of x and y) by `delta` with
// round corners. Calls `each` with every resulting polygon in order.
extern "C" void clipper_grow(const int64_t *points, size_t count, double delta,
                             void (*each)(void *, const int64_t *, size_t), void *target) {
    try {
        ClipperOffset offset;
        offset.AddPath(path_of(points, count), jtRound, etClosedPolygon);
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

typedef void (*Visit)(void *, const int64_t *, size_t, int);

// Outer polygons come before their holes, and those before what is in them.
static void walk(const PolyTree &tree, Visit each, void *target) {
    std::vector<int64_t> flat;
    for (const PolyNode *node = tree.GetFirst(); node; node = node->GetNext()) {
        flat.clear();
        for (const IntPoint &p : node->Contour) {
            flat.push_back(p.X);
            flat.push_back(p.Y);
        }
        each(target, flat.data(), node->Contour.size(), node->IsHole());
    }
}

// What the closed polygons cover together, whose points follow each other in
// `points`. Returns 0 if they cannot be read.
extern "C" int clipper_union(const int64_t *points, const size_t *counts, size_t count, int is_non_zero, Visit each,
                             void *target) {
    try {
        Clipper clipper;
        bool is_added = false;
        for (size_t i = 0; i < count; points += 2 * counts[i], ++i) {
            if (clipper.AddPath(path_of(points, counts[i]), ptSubject, true)) is_added = true;
        }
        PolyTree tree;
        PolyFillType fill = is_non_zero ? pftNonZero : pftEvenOdd;
        if (!is_added || !clipper.Execute(ctUnion, tree, fill, fill)) return 0;
        walk(tree, each, target);
        return 1;
    } catch (...) {
        return 0;
    }
}

// The outline of a wide line. `join` is 0 for square, 1 for round and 2 for
// pointed corners; `end` is 1 for closed lines, and 2 for flat, 3 for square and
// 4 for round ends.
extern "C" int clipper_stroke(const int64_t *points, size_t count, int join, int end, double miter_limit,
                              double precision, double delta, Visit each, void *target) {
    try {
        ClipperOffset offset(miter_limit, precision);
        offset.AddPath(path_of(points, count), static_cast<JoinType>(join), static_cast<EndType>(end));
        PolyTree tree;
        offset.Execute(tree, delta);
        walk(tree, each, target);
        return 1;
    } catch (...) {
        return 0;
    }
}
