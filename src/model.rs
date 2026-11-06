//! Per-model data that the protocol itself does not carry.

#[derive(Clone, Copy)]
pub struct Lod {
    pub label: &'static str,
    pub mm: f32,
    pub index: u8,
}

#[derive(Clone, Copy)]
pub struct Model {
    pub name: &'static str,
    pub usb_pids: &'static [u16],
    pub body_pids: &'static [u16],
    pub dpi_max: u16,
    pub lods: &'static [Lod],
    /// The K7 mirrors the LOD index in the config block's sensor bits 0-1.
    pub lod_in_sensor: bool,
    pub rates: &'static [u32],
}

pub const K7_ULTRA: Model = Model {
    name: "K7 Ultra",
    usb_pids: &[0x1001],
    body_pids: &[0x4150],
    dpi_max: 42000,
    lods: &[
        Lod {
            label: "0.7 mm",
            mm: 0.7,
            index: 0,
        },
        Lod {
            label: "1 mm",
            mm: 1.0,
            index: 1,
        },
        Lod {
            label: "2 mm",
            mm: 2.0,
            index: 2,
        },
    ],
    lod_in_sensor: true,
    rates: &[125, 500, 1000, 2000, 4000, 8000],
};

const LODS_42000: &[Lod] = K7_ULTRA.lods;
const LODS_26000: &[Lod] = &[
    Lod {
        label: "1 mm",
        mm: 1.0,
        index: 0,
    },
    Lod {
        label: "2 mm",
        mm: 2.0,
        index: 1,
    },
];
const RATES_8K: &[u32] = &[125, 500, 1000, 2000, 4000, 8000];

const GENERIC_42000: Model = Model {
    name: "MCHOSE (unknown 42000 DPI model)",
    usb_pids: &[],
    body_pids: &[],
    dpi_max: 42000,
    lods: LODS_42000,
    lod_in_sensor: false,
    rates: RATES_8K,
};

const GENERIC_26000: Model = Model {
    name: "MCHOSE (unknown model)",
    usb_pids: &[],
    body_pids: &[],
    dpi_max: 26000,
    lods: LODS_26000,
    lod_in_sensor: false,
    rates: RATES_8K,
};

const MODELS: &[Model] = &[K7_ULTRA];

pub fn identify(usb_pid: u16, body_pid: u16) -> Option<&'static Model> {
    MODELS.iter().find(|m| {
        m.usb_pids.contains(&usb_pid) || (body_pid != 0 && m.body_pids.contains(&body_pid))
    })
}

pub fn fallback(vid: u16) -> Model {
    if vid == 0x3837 {
        GENERIC_42000
    } else {
        GENERIC_26000
    }
}

pub fn rate_index(model: &Model, hz: u32) -> Option<u8> {
    model.rates.iter().position(|r| *r == hz).map(|i| i as u8)
}

pub fn rate_hz(model: &Model, index: u8) -> Option<u32> {
    model.rates.get(index as usize).copied()
}

pub fn lod_for_mm(model: &Model, mm: f32) -> Option<Lod> {
    model
        .lods
        .iter()
        .copied()
        .find(|l| (l.mm - mm).abs() < 0.001)
}

pub fn lod_label(model: &Model, index: u8) -> Option<&'static str> {
    model
        .lods
        .iter()
        .find(|l| l.index == index)
        .map(|l| l.label)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identifies_the_k7_by_receiver_or_body_pid() {
        assert_eq!(identify(0x1001, 0).unwrap().name, "K7 Ultra");
        assert_eq!(identify(0, 0x4150).unwrap().name, "K7 Ultra");
        assert!(identify(0x9999, 0x9999).is_none());
    }

    #[test]
    fn maps_report_rates_both_ways() {
        assert_eq!(rate_index(&K7_ULTRA, 8000), Some(5));
        assert_eq!(rate_index(&K7_ULTRA, 1000), Some(2));
        assert_eq!(rate_index(&K7_ULTRA, 3000), None);
        assert_eq!(rate_hz(&K7_ULTRA, 5), Some(8000));
    }

    #[test]
    fn maps_lod_labels() {
        assert_eq!(lod_for_mm(&K7_ULTRA, 0.7).unwrap().index, 0);
        assert_eq!(lod_for_mm(&K7_ULTRA, 2.0).unwrap().index, 2);
        assert_eq!(lod_label(&K7_ULTRA, 1), Some("1 mm"));
        assert!(lod_for_mm(&K7_ULTRA, 1.5).is_none());
    }

    #[test]
    fn falls_back_by_vendor() {
        assert_eq!(fallback(0x3837).dpi_max, 42000);
        assert_eq!(fallback(0x5253).dpi_max, 26000);
    }
}
