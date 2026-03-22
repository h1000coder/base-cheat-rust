use std::sync::OnceLock;

pub struct OffsetsTeste {
    pub reset_guest: usize,
}

pub static OFFSETS_TESTE: OffsetsTeste = OffsetsTeste {
    reset_guest: 0x4F28C48,
};

pub struct BaseOffsets {
    pub p_vm: usize,
    pub init_base: usize,
    pub il2cpp: usize
}

pub static BASE_OFFSETS: OnceLock<BaseOffsets> = OnceLock::new();