# Price a passenger's journey

Write `pub fn charges(taps: &[(u32, u8)]) -> Vec<u16>`. Each tap is an absolute minute and a zone count for one guest. Inputs are in nondecreasing time order. Money is in cents.

- Return one charge per tap in order, even for equal times. No taps gives an empty vector.
- One zone costs 275, two cost 425 and three or more cost 590.
- Zero zones costs zero and changes no charging state.
- Valid taps strictly less than 60 minutes after the last positive charge are free. Free taps never extend that window.
- Cap total charges at 700 per service day. Charge the remaining balance on a partial fare.
- Service days start at 04:00, repeat every 1440 minutes and reset both cap and transfer history. Minute zero is midnight. All u32 minutes are valid.

Example. Taps (300, 1) and (365, 2) cost [275, 425].
Boundary. Taps (239, 3) and (240, 2) cost [590, 425].
