//! The graphics cards that Vulkan offers, asked directly of its loader. The
//! structures are those of the Vulkan specification.

use std::ffi::{CStr, c_char, c_void};
use std::fmt;
use std::mem::MaybeUninit;
use std::ptr::null;
use std::sync::{Mutex, PoisonError};

use libloading::Library;

use crate::{Identity, Kind};

#[derive(Clone, Debug, PartialEq)]
pub struct Card {
    pub vendor: u32,
    pub device: u32,
    pub name: String,
    pub kind: Kind,
    /// Its place in the loader's list.
    pub index: usize,
    /// The memory of a discrete card.
    pub memory: Option<u64>,
}

impl Card {
    pub fn identity(&self) -> Identity {
        Identity { model: Some((self.vendor, self.device)), place: None, name: Some(self.name.clone()) }
    }
}

/// Vulkan is not there or does not work.
#[derive(Debug)]
pub struct Unavailable(String);

impl fmt::Display for Unavailable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Unavailable {}

impl From<libloading::Error> for Unavailable {
    fn from(e: libloading::Error) -> Self {
        Self(e.to_string())
    }
}

type Handle = *mut c_void;

#[repr(C)]
struct ApplicationInfo {
    kind: i32,
    next: *const c_void,
    name: *const c_char,
    version: u32,
    engine: *const c_char,
    engine_version: u32,
    api_version: u32,
}

#[repr(C)]
struct InstanceCreateInfo {
    kind: i32,
    next: *const c_void,
    flags: u32,
    application: *const ApplicationInfo,
    layer_count: u32,
    layers: *const *const c_char,
    extension_count: u32,
    extensions: *const *const c_char,
}

/// The start of `VkPhysicalDeviceProperties`, with room for its rest.
#[repr(C, align(8))]
struct Properties {
    api_version: u32,
    driver_version: u32,
    vendor: u32,
    device: u32,
    kind: i32,
    name: [c_char; 256],
    rest: [u8; 1024],
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Heap {
    size: u64,
    flags: u32,
}

#[repr(C)]
struct Memory {
    type_count: u32,
    types: [[u32; 2]; 32],
    heap_count: u32,
    heaps: [Heap; 16],
}

/// A heap that is on the card.
const DEVICE_LOCAL: u32 = 1;
const INCOMPLETE: i32 = 5;

type Create = unsafe extern "system" fn(*const InstanceCreateInfo, *const c_void, *mut Handle) -> i32;
type Destroy = unsafe extern "system" fn(Handle, *const c_void);
type Enumerate = unsafe extern "system" fn(Handle, *mut u32, *mut Handle) -> i32;
type GetProperties = unsafe extern "system" fn(Handle, *mut Properties);
type GetMemory = unsafe extern "system" fn(Handle, *mut Memory);

fn check(result: i32, step: &str) -> Result<(), Unavailable> {
    if result == 0 { Ok(()) } else { Err(Unavailable(format!("Vulkan {step} failed ({result})"))) }
}

/// What is asked of Vulkan, until it is dropped.
struct Instance<'l> {
    library: &'l Library,
    handle: Handle,
}

impl<'l> Instance<'l> {
    fn new(library: &'l Library) -> Result<Self, Unavailable> {
        let application = ApplicationInfo {
            kind: 0,
            next: null(),
            name: c"MinerU".as_ptr(),
            version: 0,
            engine: null(),
            engine_version: 0,
            api_version: 1 << 22 | 1 << 12,
        };
        let info = InstanceCreateInfo {
            kind: 1,
            next: null(),
            flags: 0,
            application: &raw const application,
            layer_count: 0,
            layers: null(),
            extension_count: 0,
            extensions: null(),
        };
        let mut handle = std::ptr::null_mut();
        // SAFETY: the types are those of the specification, and what the
        // structures point to lives until after the call.
        let result = unsafe { library.get::<Create>(c"vkCreateInstance")?(&raw const info, null(), &raw mut handle) };
        check(result, "create instance")?;
        Ok(Self { library, handle })
    }

    fn handles(&self) -> Result<Vec<Handle>, Unavailable> {
        // SAFETY: as above.
        let enumerate = unsafe { self.library.get::<Enumerate>(c"vkEnumeratePhysicalDevices")? };
        // the list may become longer between the two calls
        for _ in 0..3 {
            let mut count = 0;
            // SAFETY: a null pointer asks for the number.
            check(
                // SAFETY: the instance exists, and without a list only the count is filled.
                unsafe { enumerate(self.handle, &raw mut count, std::ptr::null_mut()) },
                "enumerate physical devices",
            )?;
            let mut handles = vec![std::ptr::null_mut(); count as usize];
            // SAFETY: there is room for `count` handles.
            let result = unsafe { enumerate(self.handle, &raw mut count, handles.as_mut_ptr()) };
            if result == INCOMPLETE {
                continue;
            }
            check(result, "count devices")?;
            handles.truncate(count as usize);
            return Ok(handles);
        }
        Err(Unavailable("Vulkan's list of devices kept changing".into()))
    }

    fn card(&self, index: usize, handle: Handle) -> Result<Option<Card>, Unavailable> {
        // SAFETY: the structure is only numbers, and the call fills what is
        // read; `rest` is longer than what follows the name.
        let properties = unsafe {
            let mut out = MaybeUninit::<Properties>::zeroed();
            self.library.get::<GetProperties>(c"vkGetPhysicalDeviceProperties")?(handle, out.as_mut_ptr());
            out.assume_init()
        };
        let kind = match properties.kind {
            0 => Kind::Unknown,
            1 => Kind::Integrated,
            2 => Kind::Discrete,
            3 => Kind::Virtual,
            // a processor
            _ => return Ok(None),
        };
        let memory = if kind == Kind::Discrete { self.memory(handle)? } else { None };
        // SAFETY: the specification says that the name ends with a zero.
        let name = unsafe { CStr::from_ptr(properties.name.as_ptr()) }.to_string_lossy().into_owned();
        Ok(Some(Card { vendor: properties.vendor, device: properties.device, name, kind, index, memory }))
    }

    fn memory(&self, handle: Handle) -> Result<Option<u64>, Unavailable> {
        // SAFETY: the structure is only numbers, and the call fills it.
        let memory = unsafe {
            let mut out = MaybeUninit::<Memory>::zeroed();
            self.library.get::<GetMemory>(c"vkGetPhysicalDeviceMemoryProperties")?(handle, out.as_mut_ptr());
            out.assume_init()
        };
        let heaps = &memory.heaps[..memory.heaps.len().min(memory.heap_count as usize)];
        let total = heaps.iter().filter(|heap| heap.flags & DEVICE_LOCAL != 0).map(|heap| heap.size).sum();
        Ok(Some(total).filter(|total| *total > 0))
    }
}

impl Drop for Instance<'_> {
    fn drop(&mut self) {
        // SAFETY: nothing of the instance is used after this.
        unsafe {
            if let Ok(destroy) = self.library.get::<Destroy>(c"vkDestroyInstance") {
                destroy(self.handle, null());
            }
        }
    }
}

/// All cards that Vulkan offers.
pub fn cards() -> Result<Vec<Card>, Unavailable> {
    let name = if cfg!(windows) { "vulkan-1.dll" } else { "libvulkan.so.1" };
    // SAFETY: the system's Vulkan loader.
    let library = unsafe { Library::new(name)? };
    let instance = Instance::new(&library)?;
    let handles = instance.handles()?;
    let cards = handles.into_iter().enumerate().map(|(i, handle)| instance.card(i, handle));
    cards.filter_map(Result::transpose).collect()
}

/// Makes Vulkan offer only the cards of one model to this process, as the
/// models would otherwise run on whichever comes first. Does nothing if there
/// are no others.
pub fn restrict(vendor: u32, device: u32) -> Result<(), Unavailable> {
    static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());
    let _guard = ONE_AT_A_TIME.lock().unwrap_or_else(PoisonError::into_inner);
    let is_it = |card: &Card| (card.vendor, card.device) == (vendor, device);
    let cards = cards()?;
    if !cards.iter().any(is_it) {
        return Err(Unavailable("Vulkan does not offer the graphics card any more".into()));
    }
    if cards.iter().all(is_it) {
        return Ok(());
    }
    // the loader has one way since 1.3.234, and Mesa's drivers have another
    let loader = [
        ("VK_LOADER_VENDOR_ID_FILTER", format!("{vendor:#x}")),
        ("VK_LOADER_DEVICE_ID_FILTER", format!("{device:#x}")),
    ];
    let mesa = [("MESA_VK_DEVICE_SELECT", format!("{vendor:04x}:{device:04x}!"))];
    for variables in [&loader[..], &mesa] {
        let before: Vec<_> = variables.iter().map(|(name, _)| std::env::var_os(name)).collect();
        // SAFETY: Rust's own readers wait for each other. This runs at most
        // once, before the first model is loaded on a card, when no library
        // works that reads variables.
        unsafe { variables.iter().for_each(|(name, value)| std::env::set_var(name, value)) };
        let left = self::cards().unwrap_or_default();
        if !left.is_empty() && left.iter().all(is_it) {
            return Ok(());
        }
        for ((name, _), value) in variables.iter().zip(before) {
            // SAFETY: as above.
            unsafe {
                match value {
                    Some(value) => std::env::set_var(name, value),
                    None => std::env::remove_var(name),
                }
            }
        }
    }
    Err(Unavailable("Vulkan cannot be limited to one graphics card; its loader may be too old".into()))
}

#[cfg(test)]
mod tests {
    #[test]
    fn asks_the_loader() {
        // there may be no Vulkan here, but then it says so
        match super::cards() {
            Ok(cards) => assert!(cards.iter().all(|card| card.vendor != 0 && !card.name.is_empty()), "{cards:?}"),
            Err(why) => assert!(!why.to_string().is_empty()),
        }
    }
}
