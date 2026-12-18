def get_input():
    file = open("input.txt", "r")
    puzzle_input = file.read().strip()
    file.close()
    return puzzle_input

pattern = ['r', 'o', 'y', 'g', 'b', 'v']

position = 'r'
total_dist = 0 
for destination in get_input():
    shift = pattern.index(position) + 1
    next_waypoints = pattern[shift:] + pattern[:shift] 
   
    dist = next_waypoints.index(destination) + 1
    total_dist += dist

    position = destination

print(total_dist)
