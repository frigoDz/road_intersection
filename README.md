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

- build and install SDL2:
```bash
wget https://www.libsdl.org/release/SDL2-2.30.2.tar.gz && tar -xzf SDL2-2.30.2.tar.gz && cd SDL2-2.30.2 && ./configure --prefix=$HOME/local && make -j4 && make install
```

- Run the project with: 
```bash 
PKG_CONFIG_PATH=$HOME/local/lib/pkgconfig LIBRARY_PATH=$HOME/local/lib LD_LIBRARY_PATH=$HOME/local/lib cargo run
``` 
