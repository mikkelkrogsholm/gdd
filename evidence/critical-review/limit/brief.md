# Change the reservation limit

Update both public functions in lib.rs. A history entry is (customer, show, active). Capacity is the number of seats left for the requested show. An optional receipt identifies a successful earlier request.

- reserve must enforce two active reservations per customer across all shows. Duplicate rows represent separate bookings.
- Ignore inactive rows and other customers. All integer IDs, including zero, are valid.
- A receipt always returns Replay with its original value, even if the show is now missing, full or the customer is at the limit.
- Without a receipt a missing show returns Missing before checking the limit.
- Otherwise return Limit before checking seats, then Full for zero capacity and Book for a free seat.
- The desk's offer must agree with a new reservation without a receipt. Keep the public API and existing tests.

Example. One active booking on show 1 and one on show 2 for the same guest prevent booking a free seat on show 3.
Boundary. The same guest with a receipt for a missing show still gets Replay.
