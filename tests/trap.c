#include <stddef.h>
#include <stdint.h>

struct iov {
  char *ptr;
  size_t len;
};

__attribute__((import_module("wasi_snapshot_preview1"),
               import_name("fd_write"))) int32_t
fd_write(int32_t fd, struct iov *iovs_ptr, size_t iovs_len, size_t *size);

char *HELLO = "hello, world!\n";

void _start() {
  size_t size = 0;
  struct iov io = {HELLO, 14};
  int32_t res = fd_write(1, &io, 1, &size);
  if (res == 0) {
    __builtin_trap();
  }
}
