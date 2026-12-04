# road_intersection

## Part 1 - Roads and cars

The project is basically a small traffic simulation. We have two roads crossing each other, so cars can come from 4 directions: north, south, east and west.

Each car can go straight, turn left or turn right. It chooses where to go when it is created, and it keeps the same direction until it leaves the intersection.

For the car we need to store some things like:
- position
- speed
- where it came from
- where it wants to go
- color

The color can help us know the route of the car. Like one color for straight, another for left and another for right. It doesn't really matter which colors we use, just make them different.

Cars should move with a fixed speed. But they can't just go through each other. If there is a car in front, the next car should slow down or stop and leave some space.

### Controls

The keyboard is used to add cars:

- Up: car comes from south
- Down: car comes from north
- Right: car comes from west
- Left: car comes from east
- R: add a car from a random side
- Esc: quit

We also need to check the space before adding a car. Otherwise two cars can spawn almost in the same place, which is not good.

---

## Part 2 - Lights and avoiding crashes

There are traffic lights before the intersection. They only have red and green.

Red means wait, green means the car can go, but only if the way is clear.

At first we can make the lights work in two groups:

- North and south green, east and west red.
- Then north and south red, east and west green.

And repeat this.

But there is one thing to be careful about: a car might still be inside the intersection when the lights change. So we can't just give green to the other side without checking if it is safe.

### Cars should not crash

We need to check a few things:
- a car should not hit the car in front of it
- cars should not crash inside the intersection
- turning cars should also have enough space

For cars in the same lane, we can check the distance between them. If the distance is too small, the car behind has to stop or slow down.

For the intersection, we need to check if another car is already using a path that would cross the new car's path. If it is not safe, the car waits.

### When a lane is full

We also need to know how many cars can wait in one lane.

A simple calculation is:

`capacity = lane_length / (car_length + safety_gap)`

For example, if the lane is 300 long, the car is 30 and the gap is 15:

`300 / (30 + 15) = 6 cars`

If a lane is getting full, the traffic lights should give it more time to let cars pass. The goal is to stop the queue from becoming too long.

---

## Part 3 - How to organize the code

We can split the code into a few files instead of putting everything in `main.rs`.

```text
road_intersection/
├── Cargo.toml
└── src/
    ├── main.rs
    ├── simulation.rs
    ├── road.rs
    ├── vehicle.rs
    ├── traffic_light.rs
    └── collision.rs
```

Maybe the files can work like this:

- `main.rs`: start the window and run the program.
- `simulation.rs`: update everything.
- `road.rs`: keep the road and lane information.
- `vehicle.rs`: create cars and move them.
- `traffic_light.rs`: control red and green lights.
- `collision.rs`: check distances and prevent crashes.

We can use SDL2 for the window, drawing and keyboard. The traffic rules should be separate from the drawing if possible, so the code is easier to understand.

### Order I would follow

I think it is better to do it step by step:

1. First make the window and draw the roads.
2. Add the traffic lights.
3. Make one car and draw it.
4. Add the keyboard controls to create cars.
5. Make the cars move and choose their route.
6. Make them stop at red lights.
7. Make them keep distance from each other.
8. Check that cars don't crash in the intersection.
9. Add the lane capacity and congestion logic.
10. Test it with many cars.

### Some things to test

- Cars stop at red lights.
- Cars can pass when the light is green and the road is clear.
- Cars don't get too close to each other.
- Cars don't spawn on top of another car.
- Cars follow the route they selected.
- Two cars with crossing paths don't crash.
- A full lane doesn't keep getting more cars.

The main difficult part is probably not drawing the roads. It is making the cars move correctly and making sure they don't crash. So I would work on that before spending too much time on the design.