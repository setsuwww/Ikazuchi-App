export function debounce(fn, delay = 150) {
  let timerId = null;

  function debounced(...args) {
    if (timerId !== null) {
      clearTimeout(timerId);
    }

    timerId = setTimeout(() => {
      timerId = null;
      fn(...args);
    }, delay);
  }

  debounced.cancel = () => {
    if (timerId !== null) {
      clearTimeout(timerId);
      timerId = null;
    }
  };

  return debounced;
}

export function throttle(fn, interval = 50) {
  let lastRun = 0;
  let timerId = null;
  let pendingArgs = null;

  function throttled(...args) {
    const now = Date.now();
    const remaining = interval - (now - lastRun);

    if (remaining <= 0) {
      if (timerId !== null) {
        clearTimeout(timerId);
        timerId = null;
      }
      lastRun = now;
      pendingArgs = null;
      fn(...args);
      return;
    }

    pendingArgs = args;

    if (timerId === null) {
      timerId = setTimeout(() => {
        timerId = null;
        lastRun = Date.now();
        const latestArgs = pendingArgs;
        pendingArgs = null;
        if (latestArgs) {
          fn(...latestArgs);
        }
      }, remaining);
    }
  }

  throttled.flush = () => {
    if (timerId !== null) {
      clearTimeout(timerId);
      timerId = null;
    }
    if (pendingArgs) {
      const latestArgs = pendingArgs;
      pendingArgs = null;
      lastRun = Date.now();
      fn(...latestArgs);
    }
  };

  throttled.cancel = () => {
    if (timerId !== null) {
      clearTimeout(timerId);
      timerId = null;
    }
    pendingArgs = null;
  };

  return throttled;
}
