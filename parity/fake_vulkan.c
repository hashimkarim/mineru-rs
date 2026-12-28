/* A Vulkan loader that says something else about the graphics cards: their
 * kind is FAKE_KIND (1 integrated, 2 discrete) and discrete ones have
 * FAKE_MEMORY bytes. Everything else is passed on. For parity/hardware.py. */
#include <dlfcn.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>

typedef void *(*Lookup)(void *, const char *);
static void *real(const char *name) {
    static void *library;
    if (!library) library = dlopen(getenv("REAL_VULKAN"), RTLD_NOW | RTLD_LOCAL);
    return dlsym(library, name);
}

int vkCreateInstance(const void *info, const void *a, void **out) {
    return ((int (*)(const void *, const void *, void **))real("vkCreateInstance"))(info, a, out);
}
void vkDestroyInstance(void *i, const void *a) {
    ((void (*)(void *, const void *))real("vkDestroyInstance"))(i, a);
}
int vkEnumeratePhysicalDevices(void *i, uint32_t *n, void **out) {
    return ((int (*)(void *, uint32_t *, void **))real("vkEnumeratePhysicalDevices"))(i, n, out);
}
void vkGetPhysicalDeviceProperties(void *device, uint32_t *out) {
    ((void (*)(void *, uint32_t *))real("vkGetPhysicalDeviceProperties"))(device, out);
    if (getenv("FAKE_KIND")) out[4] = atoi(getenv("FAKE_KIND"));
}
void vkGetPhysicalDeviceMemoryProperties(void *device, uint32_t *out) {
    ((void (*)(void *, uint32_t *))real("vkGetPhysicalDeviceMemoryProperties"))(device, out);
    const char *memory = getenv("FAKE_MEMORY");
    if (!memory) return;
    /* 32 types of 8 bytes after their number, then the number of heaps */
    uint64_t size = strtoull(memory, 0, 10);
    for (uint32_t i = 0; i < out[65]; i++) {
        uint32_t *heap = out + 66 + i * 4;
        if (heap[2] & 1) { memcpy(heap, &size, 8); size = 0; }
    }
}
void *vkGetInstanceProcAddr(void *instance, const char *name) {
    return ((Lookup)real("vkGetInstanceProcAddr"))(instance, name);
}
void *vkGetDeviceProcAddr(void *device, const char *name) {
    return ((Lookup)real("vkGetDeviceProcAddr"))(device, name);
}
