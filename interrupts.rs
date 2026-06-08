#[repr(C, packed)]
pub struct IdtEntry {
    pointer_low: u16,      
    gdt_selector: u16,    
    ist: u8,              
    flags: u8,             
    pointer_middle: u16,  
    pointer_high: u32,     
    reserved: u32,         
}