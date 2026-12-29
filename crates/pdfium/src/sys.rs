//! Raw PDFium entry points, resolved at run time.

use std::ffi::{c_char, c_double, c_float, c_int, c_uint, c_ulong, c_void};

#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct RectF {
    pub left: c_float,
    pub top: c_float,
    pub right: c_float,
    pub bottom: c_float,
}

/// `x' = a x + c y + e`, `y' = b x + d y + f`.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Matrix {
    pub a: c_float,
    pub b: c_float,
    pub c: c_float,
    pub d: c_float,
    pub e: c_float,
    pub f: c_float,
}

#[repr(C)]
pub struct LibraryConfig {
    pub version: c_int,
    pub user_font_paths: *mut *const c_char,
    pub isolate: *mut c_void,
    pub v8_embedder_slot: c_uint,
    pub platform: *mut c_void,
    pub renderer_type: c_int,
    pub _reserved: [usize; 4],
}

/// `FPDF_FORMFILLINFO` with every callback null, as pypdfium2 passes it. The
/// real struct has about 40 pointers; the rest is slack.
#[repr(C)]
pub struct FormFillInfo {
    pub version: c_int,
    pub _padding: c_int,
    pub callbacks: [*mut c_void; 63],
}

/// `FS_QUADPOINTSF`: four corners.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Quad {
    pub points: [[c_float; 2]; 4],
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ImageMetadata {
    pub width: c_uint,
    pub height: c_uint,
    pub horizontal_dpi: c_float,
    pub vertical_dpi: c_float,
    pub bits_per_pixel: c_uint,
    pub colorspace: c_int,
    pub marked_content_id: c_int,
}

/// `FS_SIZEF`.
#[repr(C)]
#[derive(Default)]
pub struct SizeF {
    pub width: c_float,
    pub height: c_float,
}

/// `FPDF_FILEWRITE`; `data` is ours.
#[repr(C)]
pub struct FileWrite {
    pub version: c_int,
    pub write: unsafe extern "C" fn(*mut FileWrite, *const c_void, c_ulong) -> c_int,
    pub data: Vec<u8>,
}

type Ptr = *mut c_void;

macro_rules! fns {
    ($($name:ident: fn($($arg:ty),*) $(-> $ret:ty)?;)*) => {
        #[allow(non_snake_case)]
        pub struct Fns {
            $(pub $name: unsafe extern "C" fn($($arg),*) $(-> $ret)?,)*
            _library: libloading::Library,
        }

        impl Fns {
            /// # Safety
            /// The library has to be PDFium, of a version with these functions.
            pub unsafe fn load(library: libloading::Library) -> Result<Self, libloading::Error> {
                // SAFETY: the caller has the library with these functions, which stays loaded with
                // them.
                unsafe {
                    Ok(Self {
                        $($name: *library.get(concat!(stringify!($name), "\0").as_bytes())?,)*
                        _library: library,
                    })
                }
            }
        }
    };
}

fns! {
    FPDF_InitLibraryWithConfig: fn(*const LibraryConfig);
    FPDF_DestroyLibrary: fn();
    FPDF_GetLastError: fn() -> c_ulong;
    FPDF_LoadDocument: fn(*const c_char, *const c_char) -> Ptr;
    FPDF_LoadMemDocument64: fn(*const c_void, usize, *const c_char) -> Ptr;
    FPDF_CloseDocument: fn(Ptr);
    FPDF_GetPageCount: fn(Ptr) -> c_int;
    FPDF_GetFormType: fn(Ptr) -> c_int;
    FPDFDOC_InitFormFillEnvironment: fn(Ptr, *mut FormFillInfo) -> Ptr;
    FPDFDOC_ExitFormFillEnvironment: fn(Ptr);
    FORM_OnAfterLoadPage: fn(Ptr, Ptr);
    FORM_OnBeforeClosePage: fn(Ptr, Ptr);
    FPDF_FFLDraw: fn(Ptr, Ptr, Ptr, c_int, c_int, c_int, c_int, c_int, c_int);
    FPDF_GetPageSizeByIndexF: fn(Ptr, c_int, *mut SizeF) -> c_int;
    FPDF_LoadPage: fn(Ptr, c_int) -> Ptr;
    FPDF_ClosePage: fn(Ptr);
    FPDF_GetPageWidthF: fn(Ptr) -> c_float;
    FPDF_GetPageHeightF: fn(Ptr) -> c_float;
    FPDFPage_GetRotation: fn(Ptr) -> c_int;
    FPDFPage_SetRotation: fn(Ptr, c_int);
    FPDF_PageToDevice: fn(Ptr, c_int, c_int, c_int, c_int, c_int, c_double, c_double, *mut c_int, *mut c_int) -> c_int;
    FPDF_GetPageBoundingBox: fn(Ptr, *mut RectF) -> c_int;
    FPDFPage_Flatten: fn(Ptr, c_int) -> c_int;
    FPDFBitmap_CreateEx: fn(c_int, c_int, c_int, Ptr, c_int) -> Ptr;
    FPDFBitmap_Destroy: fn(Ptr);
    FPDF_RenderPageBitmap: fn(Ptr, Ptr, c_int, c_int, c_int, c_int, c_int, c_int);
    FPDFText_LoadPage: fn(Ptr) -> Ptr;
    FPDFText_ClosePage: fn(Ptr);
    FPDFText_CountChars: fn(Ptr) -> c_int;
    FPDFText_GetBoundedText: fn(Ptr, c_double, c_double, c_double, c_double, *mut u16, c_int) -> c_int;
    FPDFText_GetUnicode: fn(Ptr, c_int) -> c_uint;
    FPDFText_IsGenerated: fn(Ptr, c_int) -> c_int;
    FPDFText_GetFontSize: fn(Ptr, c_int) -> c_double;
    FPDFText_GetFontInfo: fn(Ptr, c_int, Ptr, c_ulong, *mut c_int) -> c_ulong;
    FPDFText_GetFontWeight: fn(Ptr, c_int) -> c_int;
    FPDFText_GetCharAngle: fn(Ptr, c_int) -> c_float;
    FPDFText_GetCharBox: fn(Ptr, c_int, *mut c_double, *mut c_double, *mut c_double, *mut c_double) -> c_int;
    FPDFText_GetLooseCharBox: fn(Ptr, c_int, *mut RectF) -> c_int;
    FPDFText_GetCharOrigin: fn(Ptr, c_int, *mut c_double, *mut c_double) -> c_int;
    FPDFPage_GetAnnotCount: fn(Ptr) -> c_int;
    FPDFPage_GetAnnot: fn(Ptr, c_int) -> Ptr;
    FPDFPage_CloseAnnot: fn(Ptr);
    FPDFAnnot_GetSubtype: fn(Ptr) -> c_int;
    FPDFAnnot_GetRect: fn(Ptr, *mut RectF) -> c_int;
    FPDFAnnot_GetLink: fn(Ptr) -> Ptr;
    FPDFLink_GetDest: fn(Ptr, Ptr) -> Ptr;
    FPDFLink_GetAction: fn(Ptr) -> Ptr;
    FPDFAction_GetType: fn(Ptr) -> c_ulong;
    FPDFAction_GetDest: fn(Ptr, Ptr) -> Ptr;
    FPDFAction_GetURIPath: fn(Ptr, Ptr, Ptr, c_ulong) -> c_ulong;
    FPDFDest_GetDestPageIndex: fn(Ptr, Ptr) -> c_int;
    FPDFDest_GetLocationInPage: fn(Ptr, *mut c_int, *mut c_int, *mut c_int, *mut c_float, *mut c_float, *mut c_float) -> c_int;
    FPDFPage_CountObjects: fn(Ptr) -> c_int;
    FPDFPage_GetObject: fn(Ptr, c_int) -> Ptr;
    FPDFFormObj_CountObjects: fn(Ptr) -> c_int;
    FPDFFormObj_GetObject: fn(Ptr, c_ulong) -> Ptr;
    FPDFPageObj_GetType: fn(Ptr) -> c_int;
    FPDFPageObj_GetBounds: fn(Ptr, *mut c_float, *mut c_float, *mut c_float, *mut c_float) -> c_int;
    FPDFPageObj_GetFillColor: fn(Ptr, *mut c_uint, *mut c_uint, *mut c_uint, *mut c_uint) -> c_int;
    FPDFPageObj_GetStrokeColor: fn(Ptr, *mut c_uint, *mut c_uint, *mut c_uint, *mut c_uint) -> c_int;
    FPDFPageObj_GetClipPath: fn(Ptr) -> Ptr;
    FPDFClipPath_CountPaths: fn(Ptr) -> c_int;
    FPDFClipPath_CountPathSegments: fn(Ptr, c_int) -> c_int;
    FPDFClipPath_GetPathSegment: fn(Ptr, c_int, c_int) -> Ptr;
    FPDFPath_GetDrawMode: fn(Ptr, *mut c_int, *mut c_int) -> c_int;
    FPDFPath_CountSegments: fn(Ptr) -> c_int;
    FPDFPath_GetPathSegment: fn(Ptr, c_int) -> Ptr;
    FPDFPathSegment_GetPoint: fn(Ptr, *mut c_float, *mut c_float) -> c_int;
    FPDFPathSegment_GetType: fn(Ptr) -> c_int;
    FPDFPageObj_GetMatrix: fn(Ptr, *mut Matrix) -> c_int;
    FPDFTextObj_GetTextRenderMode: fn(Ptr) -> c_int;
    FPDFTextObj_SetTextRenderMode: fn(Ptr, c_int) -> c_int;
    FPDFTextObj_GetFont: fn(Ptr) -> Ptr;
    FPDFFont_GetBaseFontName: fn(Ptr, Ptr, usize) -> usize;
    FPDFFont_GetFamilyName: fn(Ptr, Ptr, usize) -> usize;
    FPDFFont_GetIsEmbedded: fn(Ptr) -> c_int;
    FPDFText_GetTextObject: fn(Ptr, c_int) -> Ptr;
    FPDFText_GetFillColor: fn(Ptr, c_int, *mut c_uint, *mut c_uint, *mut c_uint, *mut c_uint) -> c_int;
    FPDFText_GetStrokeColor: fn(Ptr, c_int, *mut c_uint, *mut c_uint, *mut c_uint, *mut c_uint) -> c_int;
    FPDFText_HasUnicodeMapError: fn(Ptr, c_int) -> c_int;
    FPDFFont_GetFontData: fn(Ptr, *mut u8, usize, *mut usize) -> c_int;
    FPDFLink_Enumerate: fn(Ptr, *mut c_int, *mut Ptr) -> c_int;
    FPDFLink_GetAnnot: fn(Ptr, Ptr) -> Ptr;
    FPDFLink_CountQuadPoints: fn(Ptr) -> c_int;
    FPDFLink_GetQuadPoints: fn(Ptr, c_int, *mut Quad) -> c_int;
    FPDFLink_GetAnnotRect: fn(Ptr, *mut RectF) -> c_int;
    FPDFAnnot_GetFlags: fn(Ptr) -> c_int;
    FPDFAnnot_GetFormFieldType: fn(Ptr, Ptr) -> c_int;
    FPDFAnnot_GetStringValue: fn(Ptr, *const c_char, *mut u16, c_ulong) -> c_ulong;
    FPDFAnnot_GetAP: fn(Ptr, c_int, *mut u16, c_ulong) -> c_ulong;
    FPDFPathSegment_GetClose: fn(Ptr) -> c_int;
    FPDFPageObj_GetStrokeWidth: fn(Ptr, *mut c_float) -> c_int;
    FPDFPageObj_GetIsActive: fn(Ptr, *mut c_int) -> c_int;
    FPDFPageObj_SetIsActive: fn(Ptr, c_int) -> c_int;
    FPDFPageObj_HasTransparency: fn(Ptr) -> c_int;
    FPDFPageObj_GetMarkedContentID: fn(Ptr) -> c_int;
    FPDFPageObj_CountMarks: fn(Ptr) -> c_int;
    FPDFPageObj_GetMark: fn(Ptr, c_ulong) -> Ptr;
    FPDFPageObjMark_GetName: fn(Ptr, *mut u16, c_ulong, *mut c_ulong) -> c_int;
    FPDFPageObjMark_GetParamBlobValue: fn(Ptr, *const c_char, *mut u8, c_ulong, *mut c_ulong) -> c_int;
    FPDFPageObjMark_GetParamIntValue: fn(Ptr, *const c_char, *mut c_int) -> c_int;
    FPDFImageObj_GetImageMetadata: fn(Ptr, Ptr, *mut ImageMetadata) -> c_int;
    FPDFImageObj_GetImageDataRaw: fn(Ptr, Ptr, c_ulong) -> c_ulong;
    FPDFImageObj_GetBitmap: fn(Ptr) -> Ptr;
    FPDFImageObj_GetRenderedBitmap: fn(Ptr, Ptr, Ptr) -> Ptr;
    FPDFImageObj_GetImagePixelSize: fn(Ptr, *mut c_uint, *mut c_uint) -> c_int;
    FPDF_RenderPageBitmapWithMatrix: fn(Ptr, Ptr, *const Matrix, *const RectF, c_int);
    FPDFText_IsHyphen: fn(Ptr, c_int) -> c_int;
    FPDF_GetSecurityHandlerRevision: fn(Ptr) -> c_int;
    FPDFBitmap_FillRect: fn(Ptr, c_int, c_int, c_int, c_int, c_ulong) -> c_int;
    FPDFBitmap_GetFormat: fn(Ptr) -> c_int;
    FPDFBitmap_GetWidth: fn(Ptr) -> c_int;
    FPDFBitmap_GetHeight: fn(Ptr) -> c_int;
    FPDFBitmap_GetStride: fn(Ptr) -> c_int;
    FPDFBitmap_GetBuffer: fn(Ptr) -> Ptr;
    FPDF_GetMetaText: fn(Ptr, *const c_char, Ptr, c_ulong) -> c_ulong;
    FPDF_CreateNewDocument: fn() -> Ptr;
    FPDF_ImportPagesByIndex: fn(Ptr, Ptr, *const c_int, c_ulong, c_int) -> c_int;
    FPDF_SaveAsCopy: fn(Ptr, *mut FileWrite, c_ulong) -> c_int;
    FPDF_GetDefaultSystemFontInfo: fn() -> Ptr;
    FPDF_FreeDefaultSystemFontInfo: fn(Ptr);
    FPDF_SetSystemFontInfo: fn(Ptr);
}
