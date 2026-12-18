#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef struct {
    int position;
} Dial;

typedef struct {
    char direction;
    int steps;
} Rotation;

void rotate_dial(Dial* dial, char direction, int steps) {
    if (direction == 'L') {
        (*dial).position = (*dial).position - (steps % 100);
        if ((*dial).position < 0) {
            (*dial).position = (*dial).position + 100;
        }
    } else {
        (*dial).position = ((*dial).position + steps) % 100;
    } 
};


// turn line of the input into Rotation struct
Rotation get_rotation(char* input) {
    char direction = input[0];
    int steps = atoi(input + 1);
    Rotation rot = {direction, steps};
    return rot;
}

// reads input from file
char** read_input(char* path) {
    // open file in read mode
    FILE *filePtr = fopen(path, "r");

    if (filePtr == NULL) {
        printf("Unable to open file!\n");
        return NULL;
    }

    // buffer to store each line of the file 
    char lineBuffer[8];

    char** rotations = NULL;
    int cnt = 0;

    // read each line from the file and store it in the line buffer
    while (fgets(lineBuffer, sizeof(lineBuffer), filePtr)) {
        // remove () trailing new line
        lineBuffer[strlen(lineBuffer) - 1] = '\0';
        // add line buffer to rotations array
        rotations = realloc(rotations, (cnt + 1) * sizeof(char*));
        rotations[cnt] = strdup(lineBuffer);
        cnt++;
    }
    
    // close the file 
    fclose(filePtr);
    
    // terminate array of rotations 
    rotations = realloc(rotations, (cnt + 1) * sizeof(char*));
    rotations[cnt] = NULL;

    return rotations;
}

int main(int argc, char** argv) {
    char** input = read_input("input.txt");

    Dial dial = {position: 50}; // dial with start position
    int result = 0;

    int i = 0;
    while (input[i] != NULL) {
        Rotation rot = get_rotation(input[i]);
        rotate_dial(&dial, rot.direction, rot.steps); 
        if (dial.position == 0) {
            result++;
        }
        i++;
    }

    printf("Result: %i\n", result);

    return 0;
}
