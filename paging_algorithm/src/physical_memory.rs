use std::collections::HashMap;

pub type Word = usize;
pub type Page = Vec<Word>;

// Constants (replace with your actual values)
pub const NUM_FRAMES: usize = 16;
pub const PAGE_SIZE: usize = 256;
pub const NUM_PAGES: usize = 1024;
pub const RAM_SIZE: usize = NUM_FRAMES * PAGE_SIZE;

pub struct PhysicalMemory {
    ram: Vec<Page>,
    swap_file: HashMap<usize, Page>,
    evict_counter: usize,
}

impl PhysicalMemory {
    pub fn new() -> Self {
        Self {
            ram: vec![vec![0; PAGE_SIZE]; NUM_FRAMES],
            swap_file: HashMap::new(),
            evict_counter: 0,
        }
    }

    pub fn pm_read(&self, physical_address: usize) -> Word {
        assert!((physical_address as usize) < RAM_SIZE);
        let frame_index = (physical_address as usize) / PAGE_SIZE;
        let offset = (physical_address as usize) % PAGE_SIZE;
        self.ram[frame_index][offset]
    }

    pub fn pm_write(&mut self, physical_address: usize, value: Word) {
        assert!((physical_address as usize) < RAM_SIZE);
        let frame_index = (physical_address as usize) / PAGE_SIZE;
        let offset = (physical_address as usize) % PAGE_SIZE;
        self.ram[frame_index][offset] = value;
    }

    pub fn pm_evict(&mut self, frame_index: usize, evicted_page_index: usize) {
        assert!((frame_index as usize)  < NUM_FRAMES);
        assert!(evicted_page_index < NUM_PAGES as usize);
        assert!(!self.swap_file.contains_key(&evicted_page_index));

        let page = self.ram[frame_index as usize].clone();
        self.swap_file.insert(evicted_page_index, page);
        self.evict_counter += 1;
    }

    pub fn pm_restore(&mut self, frame_index: usize, restored_page_index: usize) {
        assert!((frame_index as usize) < NUM_FRAMES);

        if let Some(page) = self.swap_file.remove(&restored_page_index) {
            self.ram[frame_index as usize] = page;
        }
        // else: first reference, RAM frame stays as-is
    }

    pub fn print_ram(&self) {
        for i in 0..RAM_SIZE {
            let value = self.pm_read(i as usize);
            println!("{}: {}", i, value);
        }
    }

    pub fn print_eviction_counter(&self) {
        println!("{}", self.evict_counter);
    }
}
