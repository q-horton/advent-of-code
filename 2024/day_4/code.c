#include <stdbool.h>
#include <stdlib.h>
#include <stdio.h>
#include <string.h>

#define MIN_LENGTH 32

typedef struct {
  char* data;
  unsigned int length;
  unsigned int capacity;
} String;

typedef struct {
  String* lines;
  unsigned int length;
  unsigned int capacity;
} Input;

const char xmas[5] = "XMAS";

char get_in_char(Input* input, unsigned int x, unsigned int y) {
  if (y >= input->length) {
    return 0;
  }
  if (x >= input->lines[y].length) {
    return 0;
  }
  return input->lines[y].data[x];
}

long part_one(Input input) {
  int count = 0;
  for (int y = 0; y < (int)input.length; y++) {
    String* line = &input.lines[y];
    for (int x = 0; x < (int)line->length; x++) {
      char curr = line->data[x];
      if (curr == 'X') {
        for (int dir = 0; dir < 8; dir++) {
          int dx, dy;
          switch (dir) {
            case 0:
              dx = 1;
              dy = 0;
              break;
            case 1:
              dx = 1;
              dy = -1;
              break;
            case 2:
              dx = 0;
              dy = -1;
              break;
            case 3:
              dx = -1;
              dy = -1;
              break;
            case 4:
              dx = -1;
              dy = 0;
              break;
            case 5:
              dx = -1;
              dy = 1;
              break;
            case 6:
              dx = 0;
              dy = 1;
              break;
            case 7:
            default:
              dx = 1;
              dy = 1;
              break;
          }
          bool word = true;
          for (int k = 0; k < 4; k++) {
            char token = get_in_char(&input, x + k * dx, y + k * dy);
            if (token != xmas[k]) {word = false; break;}
          }
          if (word) {
            count++;
          }
        }
      }
    }
  }
  
  return count;
}

long part_two(Input input) {
  int count = 0;
  for (int y = 0; y < (int)input.length; y++) {
    String* line = &input.lines[y];
    for (int x = 0; x < (int)line->length; x++) {
      char curr = line->data[x];
      if (curr == 'A') {
        char down_diag = get_in_char(&input, x - 1, y - 1) ^ get_in_char(&input, x + 1, y + 1);
        char up_diag = get_in_char(&input, x - 1, y + 1) ^ get_in_char(&input, x + 1, y - 1);
        if ((down_diag ^ 'S') == 'M' && (up_diag ^ 'S') == 'M') {
          count++;
        }
      }
    }
  }
  
  return count;
}

Input read_input() {
  // Initialise input structure
  Input input;
  input.lines = calloc(MIN_LENGTH, sizeof(String));
  input.length = 0;
  input.capacity = MIN_LENGTH;

  // Read lines
  String line;
  line.data = calloc(MIN_LENGTH + 1, sizeof(char));
  line.length = 0;
  line.capacity = MIN_LENGTH;

  FILE* file = fopen("input.txt", "r");
  int c = fgetc(file);
  
  while(c != EOF) {
    // Check next char for end of line
    if (c == '\n') {
      // Remove any carriage returns
      if (line.length > 0 && line.data[line.length - 1] == '\r') {
        line.length--;
        line.data[line.length] = '\0';
      } else {
        line.data[line.length] = '\0';
      }

      // Grow input capacity if required
      if (input.length >= input.capacity) {
        input.lines = realloc(input.lines, 2 * input.capacity * sizeof(String));
        input.capacity = 2 * input.capacity;
      }

      // Insert new line to input
      input.lines[input.length] = line;
      input.length++;
      line.data = calloc(MIN_LENGTH + 1, sizeof(char));
      line.length = 0;
      line.capacity = MIN_LENGTH;
    } else {
      // Check other next chars
      if (line.length >= line.capacity) {
        line.data = realloc(line.data, (2 * line.capacity + 1) * sizeof(char));
        line.capacity = 2 * line.capacity;
      }
      line.data[line.length] = c;
      line.length++;
    }

    // Read next char
    c = fgetc(file);
  }

  return input;
}

void free_input(Input input) {
  for (unsigned int i = 0; i < input.length; i++) {
    free(input.lines[i].data);
  }
  free(input.lines);
}

int main(int argc, char** argv) {
  Input input = read_input();
  
  if (argc == 1) {
    printf("Part 1 result:\r\n%ld\r\n", part_one(input));
    printf("Part 2 result:\r\n%ld\r\n", part_two(input));
  } else if (argc == 2 && !strcmp(argv[1], "1")) {
    printf("Part 1 result:\r\n%ld\r\n", part_one(input));
  } else if (argc == 2 && !strcmp(argv[1], "2")) {
    printf("Part 2 result:\r\n%ld\r\n", part_two(input));
  }

  free_input(input);
  
  return 0;
}
