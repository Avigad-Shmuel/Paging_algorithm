use crate::{memory_constants::*, physical_memory::PhysicalMemory};

fn VMinitialize() -> PhysicalMemory {
    let mut pm = PhysicalMemory::new();
    for i in 0..PAGE_SIZE {
        pm.pm_write(i, 0);
    }
    pm
}

fn VMread(pm: PhysicalMemory, virtual_address: usize) -> Result<Word, &'static str> {
    
    Ok(32)
}
fn VMwrite(pm: PhysicalMemory, virtual_address: usize, value: Word) -> Result<(), &'static str> {
    
    Ok(())
}
