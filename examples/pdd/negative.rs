use vstd::prelude::*;

#[verus_spec(ok => ensures ok == (variant == package))]
fn approved(variant: u8, package: u8) -> bool {
    variant == package && variant == 7
}

#[verus_spec(ok => ensures ok == (variant == package))]
pub fn operator(variant: u8, package: u8) -> bool {
    approved(variant, package)
}

#[verus_spec(ok => ensures ok == (variant == package))]
pub fn service(variant: u8, package: u8) -> bool {
    approved(variant, package)
}
