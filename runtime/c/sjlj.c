int wa2x_setjmp(void *buf, void (*callback)(void *), void *payload) {
  if (__builtin_setjmp(buf) != 0) {
    return 1;
  }
  callback(payload);
  return 0;
}

void wa2x_longjmp(void *buf) { __builtin_longjmp(buf, 1); }