#include <stdbool.h>
#include <stdlib.h>
#include <stdint.h>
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

enum State {
  M,
  U,
  L,
  OPEN,
  INTA,
  COMMA,
  INTB,
  CLOSE,
  D,
  O,
  N,
  APOS,
  T
};

long part_one(Input input) {
  uint64_t total = 0;
  for (unsigned int line_idx = 0; line_idx < input.length; line_idx++) {
    String* line = &input.lines[line_idx];
    enum State state = M;

    unsigned int i = 0, num_start;
    uint32_t a = 0, b = 0;
    while (i < line->length) {
      switch (state) {
        case M:
          if (line->data[i] == 'm') {
            state = U;
          }
          i++;
          break;
        case U:
          if (line->data[i] == 'u') {
            state = L;
            i++;
          } else {
            state = M;
          }
          break;
        case L:
          if (line->data[i] == 'l') {
            state = OPEN;
            i++;
          } else {
            state = M;
          }
          break;
        case OPEN:
          if (line->data[i] == '(') {
            state = INTA;
            i++;
            a = 0;
            num_start = i;
          } else {
            state = M;
          }
          break;
        case INTA:
          if (line->data[i] == ',' && i - num_start > 0) {
            state = COMMA;
          } else if (i - num_start >= 3) {
            state = M;
          } else if (line->data[i] >= '0' && line->data[i] <= '9') {
            a = a * 10 + (line->data[i] - '0');
            i++;
          } else {
            state = M;
          }
          break;
        case COMMA:
          state = INTB;
          i++;
          b = 0;
          num_start = i;
          break;
        case INTB:
          if (line->data[i] == ')' && i - num_start > 0) {
            state = CLOSE;
          } else if (i - num_start >= 3) {
            state = M;
          } else if (line->data[i] >= '0' && line->data[i] <= '9') {
            b = b * 10 + (line->data[i] - '0');
            i++;
          } else {
            state = M;
          }
          break;
        case CLOSE:
          total += a * b;
          state = M;
          i++;
          break;
        default:
          state = M;
          break;
      }
    }
  }
  
  return total;
}

enum Inst {
  MUL,
  DO,
  DONT
};

long part_two(Input input) {
  uint64_t total = 0;
  bool enabled = true;
  for (unsigned int line_idx = 0; line_idx < input.length; line_idx++) {
    String* line = &input.lines[line_idx];
    enum State state = M;
    enum Inst inst;

    unsigned int i = 0, num_start;
    uint32_t a = 0, b = 0;
    while (i < line->length) {
      switch (state) {
        case M:
          if (line->data[i] == 'm') {
            state = U;
          } else if (line->data[i] == 'd') {
            state = D;
            break;
          }
          i++;
          break;
        case U:
          if (line->data[i] == 'u') {
            state = L;
            i++;
          } else {
            state = M;
          }
          break;
        case L:
          if (line->data[i] == 'l') {
            inst = MUL;
            state = OPEN;
            i++;
          } else {
            state = M;
          }
          break;
        case D:
          if (line->data[i] == 'd') {
            state = O;
            i++;
          } else {
            state = M;
          }
          break;
        case O:
          if (line->data[i] == 'o') {
            i++;
            if (i >= line->length) {
              break;
            } else if (line->data[i] == 'n') {
              state = N;
            } else if (line->data[i] == '(') {
              inst = DO;
              state = OPEN;
            }
          } else {
            state = M;
          }
          break;
        case N:
          state = APOS;
          i++;
          break;
        case APOS:
          if (line->data[i] == '\'') {
            state = T;
            i++;
          } else {
            state = M;
          }
          break;
        case T:
          if (line->data[i] == 't') {
            inst = DONT;
            state = OPEN;
            i++;
          } else {
            state = M;
          }
          break;
        case OPEN:
          if (line->data[i] == '(') {
            i++;
            if (line->data[i] == ')') {
              state = CLOSE;
            } else {
              state = INTA;
              a = 0;
              b = 0;
              num_start = i;
            }
          } else {
            state = M;
          }
          break;
        case INTA:
          if (line->data[i] == ',' && i - num_start > 0) {
            state = COMMA;
          } else if (i - num_start >= 3) {
            state = M;
          } else if (line->data[i] >= '0' && line->data[i] <= '9') {
            a = a * 10 + (line->data[i] - '0');
            i++;
          } else {
            state = M;
          }
          break;
        case COMMA:
          state = INTB;
          i++;
          num_start = i;
          break;
        case INTB:
          if (line->data[i] == ')' && i - num_start > 0) {
            state = CLOSE;
          } else if (i - num_start >= 3) {
            state = M;
          } else if (line->data[i] >= '0' && line->data[i] <= '9') {
            b = b * 10 + (line->data[i] - '0');
            i++;
          } else {
            state = M;
          }
          break;
        case CLOSE:
          switch (inst) {
            case MUL:
              if (enabled) {
                total += a * b;
              }
              break;
            case DO:
              enabled = true;
              break;
            case DONT:
              enabled = false;
              break;
          }
          state = M;
          i++;
          break;
        default:
          state = M;
          break;
      }
    }
  }
  
  return total;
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
