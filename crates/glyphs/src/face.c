/* What this project needs of FreeType, callable from Rust. Every face has a
   library of its own, so that threads never share one. */
#include <ft2build.h>
#include <stdlib.h>
#include FT_FREETYPE_H
#include FT_ADVANCES_H
#include FT_BITMAP_H
#include FT_GLYPH_H

typedef struct {
    FT_Library library;
    FT_Face face;
    FT_Bitmap gray;
} glyphs_face;

typedef struct {
    /* The box of the outline in whole pixels. */
    int x_min, y_min, x_max, y_max;
    int left, top;
    unsigned int width, rows;
    int pitch;
    const unsigned char *pixels;
} glyphs_glyph;

void glyphs_close(glyphs_face *self) {
    if (self->face) FT_Done_Face(self->face);
    if (self->library) {
        FT_Bitmap_Done(self->library, &self->gray);
        FT_Done_FreeType(self->library);
    }
    free(self);
}

/* `data` has to stay where it is as long as the face is used. */
glyphs_face *glyphs_open(const unsigned char *data, long size, int pixels) {
    glyphs_face *self = calloc(1, sizeof(glyphs_face));
    if (!self) return NULL;
    FT_Bitmap_Init(&self->gray);
    FT_Size_RequestRec request = {FT_SIZE_REQUEST_TYPE_NOMINAL, pixels * 64, pixels * 64, 0, 0};
    if (FT_Init_FreeType(&self->library) || FT_New_Memory_Face(self->library, data, size, 0, &self->face) ||
        FT_Request_Size(self->face, &request)) {
        glyphs_close(self);
        return NULL;
    }
    return self;
}

/* Ascender, descender (26.6), how much a unit of the font is (16.16), and
   units per em. */
void glyphs_metrics(const glyphs_face *self, long out[4]) {
    out[0] = self->face->size->metrics.ascender;
    out[1] = self->face->size->metrics.descender;
    out[2] = self->face->size->metrics.x_scale;
    out[3] = self->face->units_per_EM;
}

unsigned int glyphs_index(const glyphs_face *self, unsigned int character) {
    return FT_Get_Char_Index(self->face, character);
}

/* How far a glyph moves the pen without hinting, in 16.16 pixels. */
long glyphs_advance(const glyphs_face *self, unsigned int glyph) {
    FT_Fixed advance = 0;
    if (FT_Get_Advance(self->face, glyph, FT_LOAD_DEFAULT | FT_LOAD_NO_HINTING, &advance)) return 0;
    return advance;
}

/* The same with hinting, in 26.6 pixels; negative if the glyph cannot be read. */
long glyphs_hinted_advance(glyphs_face *self, unsigned int glyph) {
    return FT_Load_Glyph(self->face, glyph, FT_LOAD_DEFAULT) ? -1 : self->face->glyph->metrics.horiAdvance;
}

/* How much closer two glyphs are by the font's `kern` table, in 26.6 pixels. */
long glyphs_kerning(const glyphs_face *self, unsigned int left, unsigned int right) {
    FT_Vector out = {0, 0};
    if (FT_HAS_KERNING(self->face) && FT_Get_Kerning(self->face, left, right, FT_KERNING_DEFAULT, &out)) return 0;
    return out.x;
}

/* Reads a glyph, and draws it if asked to. The pixels are valid until the next
   call. */
int glyphs_load(glyphs_face *self, unsigned int glyph, int is_drawn, glyphs_glyph *out) {
    FT_Error error = FT_Load_Glyph(self->face, glyph, is_drawn ? FT_LOAD_RENDER : FT_LOAD_DEFAULT);
    if (error) return error;
    FT_GlyphSlot slot = self->face->glyph;
    if (!is_drawn) {
        FT_Glyph copy;
        FT_BBox box;
        error = FT_Get_Glyph(slot, &copy);
        if (error) return error;
        FT_Glyph_Get_CBox(copy, FT_GLYPH_BBOX_PIXELS, &box);
        FT_Done_Glyph(copy);
        out->x_min = box.xMin;
        out->y_min = box.yMin;
        out->x_max = box.xMax;
        out->y_max = box.yMax;
        return 0;
    }
    FT_Bitmap *bitmap = &slot->bitmap;
    int scale = 1;
    if (bitmap->buffer && bitmap->pixel_mode != FT_PIXEL_MODE_GRAY) {
        if (bitmap->pixel_mode == FT_PIXEL_MODE_MONO) scale = 255;
        else if (bitmap->pixel_mode == FT_PIXEL_MODE_GRAY2) scale = 85;
        else if (bitmap->pixel_mode == FT_PIXEL_MODE_GRAY4) scale = 17;
        else return FT_Err_Unimplemented_Feature;
        error = FT_Bitmap_Convert(self->library, bitmap, &self->gray, 1);
        if (error) return error;
        bitmap = &self->gray;
        for (unsigned int i = 0; i < bitmap->rows * (unsigned int)abs(bitmap->pitch); i++) {
            bitmap->buffer[i] = (unsigned char)(bitmap->buffer[i] * scale);
        }
    }
    out->left = slot->bitmap_left;
    out->top = slot->bitmap_top;
    out->width = bitmap->width;
    out->rows = bitmap->rows;
    out->pitch = bitmap->pitch;
    out->pixels = bitmap->buffer;
    return 0;
}
