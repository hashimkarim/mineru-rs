/* FreeType's own options, without packed fonts: `src/gzip` and `src/lzw` are not here. */
#include <freetype/config/ftoption.h>
#undef FT_CONFIG_OPTION_USE_ZLIB
#undef FT_CONFIG_OPTION_USE_LZW
