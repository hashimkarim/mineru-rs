//! 长图规划的薄绑定，借用连续 RGB 缓冲区并验证参数，不返回全幅分析数组。

use pyo3::{
    exceptions::{PyMemoryError, PyValueError},
    prelude::*,
    types::PyBytes,
};

/// 接受连续无符号字节缓冲区。借用不可变字节或复制其他缓冲区后，释放 GIL 进行规划。
#[pyfunction]
#[pyo3(signature = (data, width, height, target_ratio, max_analysis_pixels, max_candidates, max_search_edges, max_pages, protected_ranges=None, max_page_height=None, stage_guards=None))]
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn image_partition_plan(
    py: Python<'_>,
    data: &Bound<'_, PyAny>,
    width: usize,
    height: usize,
    target_ratio: f64,
    max_analysis_pixels: usize,
    max_candidates: usize,
    max_search_edges: usize,
    max_pages: usize,
    protected_ranges: Option<Vec<[usize; 2]>>,
    max_page_height: Option<usize>,
    stage_guards: Option<(Vec<[usize; 2]>, Vec<[usize; 2]>)>,
) -> PyResult<(
    Vec<usize>,
    Vec<[usize; 2]>,
    Vec<[usize; 2]>,
    [usize; 6],
    Vec<[usize; 2]>,
    Vec<[usize; 2]>,
)> {
    let input = pyo3::types::byte_buffer(data)?;
    if input.is_empty()
        || width.checked_mul(height).and_then(|n| n.checked_mul(3)) != Some(input.len())
    {
        return Err(PyValueError::new_err(
            "expected C-contiguous uint8 RGB buffer matching image dimensions",
        ));
    }
    let (primary, tight) = stage_guards.unwrap_or_default();
    let run = |input: &[u8]| {
        docvortex_core::image_partition::plan_rgb_with_guards(
            input,
            width,
            height,
            target_ratio,
            max_analysis_pixels,
            max_candidates,
            max_search_edges,
            max_pages,
            protected_ranges.as_deref().unwrap_or(&[]),
            max_page_height,
            (&primary, &tight),
        )
    };
    let plan = py.detach(|| run(&input))
    .map_err(|error| {
        if error.starts_with("resource_limit:") {
            PyMemoryError::new_err(error)
        } else {
            PyValueError::new_err(error)
        }
    })?;
    Ok((
        plan.cuts,
        plan.tall_regions,
        plan.short_regions,
        [
            plan.analysis_size[0],
            plan.analysis_size[1],
            plan.component_count,
            plan.candidate_count,
            plan.rejected_count,
            plan.evaluated_edges,
        ],
        plan.table_boundaries,
        plan.soft_boundaries,
    ))
}

/// 在释放 GIL 后恢复整批 PNG 扫描行，交还像素和下一批解码所需的行状态。
#[pyfunction]
#[pyo3(signature = (scanlines, prev_row, width, color_type, palette=None, trns=None))]
pub fn png_unfilter_to_rgb<'py>(
    py: Python<'py>,
    scanlines: &[u8],
    prev_row: &[u8],
    width: usize,
    color_type: u8,
    palette: Option<&[u8]>,
    trns: Option<&[u8]>,
) -> PyResult<(Bound<'py, PyBytes>, Bound<'py, PyBytes>)> {
    let (rgb, last) = py
        .detach(|| {
            docvortex_core::png_stream::unfilter_to_rgb(
                scanlines, prev_row, width, color_type, palette, trns,
            )
        })
        .map_err(PyValueError::new_err)?;
    Ok((PyBytes::new(py, &rgb), PyBytes::new(py, &last)))
}
