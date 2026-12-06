# road_intersection
 
Traffic simulation with SDL2.
 
## Keys
 
- Up: car from the south
- Down: car from the north
- Right: car from the west
- Left: car from the east
- R: car from a random direction
- Esc: quit
 
## Route colors
 
- Yellow: turns right
- Blue: turns left
- White: goes straight
 
## Traffic lights
 
One lane is green at a time and the next one only turns green once the intersection is empty, so cars never collide. The next lane is picked round-robin, and a lane close to its capacity (`floor(lane_length / (vehicle_length + safety_gap))`) gets priority. Green lasts at most 5 seconds.

## Usage

Run the project with:
```bash
cargo run
```
