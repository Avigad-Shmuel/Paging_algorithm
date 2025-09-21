
pub type Word = i32;

// constants
pub const WORD_WIDTH: usize = std::mem::size_of::<Word>() * 8;
pub const OFFSET_WIDTH: usize = 4;
pub const PAGE_SIZE: usize = 1 << OFFSET_WIDTH;
pub const PHYSICAL_ADDRESS_WIDTH: usize = 10;
pub const RAM_SIZE: usize = 1 << PHYSICAL_ADDRESS_WIDTH;
pub const VIRTUAL_ADDRESS_WIDTH: usize = 20;
pub const VIRTUAL_MEMORY_SIZE: usize = 1 << VIRTUAL_ADDRESS_WIDTH;
pub const NUM_FRAMES: usize = RAM_SIZE / PAGE_SIZE;
pub const NUM_PAGES: usize = VIRTUAL_MEMORY_SIZE / PAGE_SIZE;
pub const TABLES_DEPTH: usize =
    (VIRTUAL_ADDRESS_WIDTH - OFFSET_WIDTH) / OFFSET_WIDTH + if (VIRTUAL_ADDRESS_WIDTH - OFFSET_WIDTH)%OFFSET_WIDTH == 0 {0} else {1};

pub const WEIGHT_EVEN: usize = 4;
pub const WEIGHT_ODD: usize = 2;
