use binrw::{BinRead, BinReaderExt, BinResult};

#[derive(BinRead)]
pub struct OLKFile {
    file_count: u32,
    pub magic: u32,

    pub alignment_value: u32,
    reserved: u32,

    pub olk_root: OLKEntry,
    #[br(args{count: file_count as usize})]
    pub olk_entrys: Vec<OLKEntry>,
}

#[derive(BinRead, Copy, Clone)]
#[derive(Default)]
pub struct OLKEntry {
    pub offset: u32,
    pub size: u32,
    pub time: u32,
    reserved: u32
}