#include <stdlib.h>
#include <stdio.h>
#include <string.h>
#include <stdbool.h>
#include <inttypes.h>


typedef struct {
    uint64_t start;
    uint64_t end;
} Range;

typedef struct {
    Range* ranges;
    int length;
} RangeArray;

typedef struct {
    uint64_t* valid_ids;
    int length;
} ValidIdArray;

RangeArray split_into_ranges(char* input) {
    /* First: split on delimiter , into separate ranges e.g. 11-22 and save 
     * them into an array */
    char** range_tokens = NULL;

    int cnt = 0;
    // sequence of calls to strtok breaks string into tokens
    char* token = strtok(input, ","); 
    while(token != NULL) {
        range_tokens = realloc(range_tokens, (cnt + 1) * sizeof(char*));
        range_tokens[cnt] = token;
        range_tokens[cnt][strlen(token)] = '\0';

        cnt++;
        token = strtok(NULL, ","); // get next sequence
    }

    range_tokens = realloc(range_tokens, (cnt + 1) * sizeof(char*));
    range_tokens[cnt] = NULL;

    /* Second: split ranges on - into start and endpoint and save them in an
     * in an array of Range structs */

    Range* ranges = malloc(cnt * sizeof(Range));

    for(int i = 0; i < cnt; i++) {

        // pointer to first occurence of '-'
        char* split_pos = strchr(range_tokens[i], '-'); 
        // pointer to end of the string
        char* last_pos = range_tokens[i] + strlen(range_tokens[i]) - 1;

        // get start position of range
        size_t len_str_start = split_pos - range_tokens[i];
        char str_start[len_str_start]; // destination buffer for strncpy
        strncpy(str_start, range_tokens[i], len_str_start);
        str_start[len_str_start] = '\0'; // terminate string
        //int start = atoi(str_start); old
        uint64_t start = strtoull(str_start, NULL, 10); // new

        // get end position of range 
        size_t len_str_end = last_pos - split_pos;
        char str_end[len_str_end];
        strncpy(str_end, range_tokens[i] + len_str_start + 1, len_str_end);
        str_end[len_str_end] = '\0'; // terminate string
        //int end = atoi(str_end); // old
        uint64_t end = strtoull(str_end, NULL, 10); // new

        Range range = {start, end};

        ranges[i] = range;
    }    

    RangeArray arrRanges = {ranges, cnt};

    return arrRanges;
}

// helper function for valid_ids_of_range()
// check if id valid (first half of digits equal to the second half)
bool valid_id_check(uint64_t id) {
    // 1. create an array of the digits of the id
    uint64_t* digits = NULL;
    int cnt = 0;
    while (id != 0) {
        digits = realloc(digits, (cnt + 1) * sizeof(uint64_t));
        digits[cnt] = id % 10;
        id /= 10;
        cnt++;
    }

    // 2. use array of digits to check if first half matches second
    if (cnt % 2 != 0) {
        free(digits);
        return false;
    } else {
        for (int i = 0; i < cnt / 2; i++) {
            if (digits[i] != digits[(cnt / 2) + i]) {
                free(digits);
                return false;
            }
        }
        free(digits);
        return true;
    }
}

// helper function for sum_of_valid_ids()
// returns array of valid ids in a given range
ValidIdArray valid_ids_of_range(Range range) {
    uint64_t* valid_ids = NULL;
    int cnt = 0;

    for (uint64_t id = range.start; id <= range.end; id++) {
        if (valid_id_check(id)) {
            valid_ids = realloc(valid_ids, (cnt + 1) * sizeof(uint64_t));
            valid_ids[cnt] = id;
            cnt++;
        }
    }

    ValidIdArray arrValidIds = {valid_ids, cnt};

    return arrValidIds;
}

// returns sum of all valid ids
uint64_t sum_of_valid_ids(RangeArray arrRanges) {
    uint64_t sum = 0;

    for (int i = 0; i < arrRanges.length; i++) {
        ValidIdArray valid_ids = valid_ids_of_range(arrRanges.ranges[i]);
        for (int j = 0; j < valid_ids.length; j++) {
            sum += valid_ids.valid_ids[j];
        }
    }

    return sum;
}


// reads input from file (single line)
char* read_input(char* path) {
    FILE* filePtr;
    char* lineBuffer = NULL; // malloc get called later internally
    size_t len = 0;
    ssize_t nread;

    // open file in read mode
    filePtr = fopen(path, "r");

    if (filePtr == NULL) {
        printf("Unable to open file!\n");
        return NULL;
    }

    // read line from stream (filePtr), storing address into buffer (lineBuffer)
    nread = getline(&lineBuffer, &len, filePtr); // -1 means error

    if (nread == -1) {
        printf("Unable to read line!\n");
        free(lineBuffer);
        return NULL;
    }

    fclose(filePtr);

    // remove trailing new line
    if (lineBuffer[nread - 1] == '\n') {
        lineBuffer[nread - 1] = '\0';
    }

    return lineBuffer;
}

int main(int argc, char** argv) {
    char* input = read_input("input.txt");

    RangeArray arrRanges = split_into_ranges(input);

    uint64_t result = sum_of_valid_ids(arrRanges);

    printf("Result: %" PRIu64 "\n", result);

    free(input);
    free(arrRanges.ranges);
    return 0;
}
