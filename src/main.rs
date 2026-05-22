#![no_std]
#![no_main]

#[no_mangle]
fn efi main (_image_handle: EfiHandle, efi_system_table: &EfiSystemTable) {
    let efi_graphics_output_protcol
    loop {}
}

use core::panic::PanicInfo;

#[panic_handler]
fn panic(_info: &PanicInfo) -> !{
    loop {}
}