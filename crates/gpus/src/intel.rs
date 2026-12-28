//! The generations of Intel's graphics, by the numbers of the cards.

use crate::vendor;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Generation {
    Old,
    XeLp,
    XeHpg,
    XeLpg,
    Xe2Lpg,
    Xe2Hpg,
    Xe3Lpg,
    Xe3LpgXs,
}

/// The generation of a card of Intel, if it is known.
pub fn generation(device: u32) -> Option<Generation> {
    if device > 0xffff {
        return None;
    }
    Some(match device >> 8 {
        0x01 | 0x04 | 0x0a | 0x0c | 0x0d | 0x0f | 0x16 | 0x22 | 0x19 | 0x31 | 0x3e | 0x5a | 0x59 | 0x87 | 0x9b
        | 0x8a | 0x45 | 0x4e | 0x98 => Generation::Old,
        0x46 | 0x4c | 0x49 | 0x9a | 0xa7 => Generation::XeLp,
        0x4f | 0x56 => Generation::XeHpg,
        0x7d | 0xb6 => Generation::XeLpg,
        0x64 => Generation::Xe2Lpg,
        0xe2 => Generation::Xe2Hpg,
        0xb0 => Generation::Xe3Lpg,
        0xfd => Generation::Xe3LpgXs,
        _ => return None,
    })
}

/// Whether the models run well with WebGPU on a card. Older ones of Intel are
/// left out.
pub fn runs_webgpu(vendor: u32, device: u32) -> bool {
    let is_old = || matches!(generation(device), None | Some(Generation::Old | Generation::XeLp));
    vendor != vendor::INTEL || !is_old()
}

/// Whether llama.cpp has to give work to the card piece by piece.
pub fn needs_pauses(vendor: u32, device: u32) -> bool {
    let is_old = || matches!(generation(device), Some(Generation::Old | Generation::XeLp | Generation::XeLpg));
    vendor == vendor::INTEL && is_old()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generations() {
        assert!(runs_webgpu(vendor::NVIDIA, 0x1e87) && !needs_pauses(vendor::NVIDIA, 0x1e87));
        assert!(!runs_webgpu(vendor::INTEL, 0x9a49) && needs_pauses(vendor::INTEL, 0x9a49));
        assert!(runs_webgpu(vendor::INTEL, 0x7d55) && needs_pauses(vendor::INTEL, 0x7d55));
        assert!(runs_webgpu(vendor::INTEL, 0xe20b) && !needs_pauses(vendor::INTEL, 0xe20b));
        assert!(!runs_webgpu(vendor::INTEL, 0x12345) && !runs_webgpu(vendor::INTEL, 0x0200));
    }
}
