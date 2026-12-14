<script setup>
defineProps({
  label: {
    type: String,
    default: "Ikazuchi mascot sitting calmly",
  },
});
</script>

<template>
  <svg
    viewBox="0 0 140 140"
    class="mascot-svg h-full w-full overflow-visible"
    role="img"
    :aria-label="label"
  >
    <!-- Ground shadow -->
    <ellipse
      cx="70"
      cy="126"
      rx="32"
      ry="5.5"
      fill="rgba(147, 51, 234, 0.16)"
      class="idle-shadow"
    />

    <g class="idle-float">
      <!-- Tail -->
      <g class="idle-tail">
        <path
          d="M90 112 C108 112, 118 96, 111 85 C106 78, 97 83, 100 92 C102 99, 95 105, 88 106"
          fill="#c084fc"
          stroke="#18181b"
          stroke-width="3.6"
          stroke-linecap="round"
          stroke-linejoin="round"
        />
      </g>

      <!-- Body -->
      <g class="idle-body">
        <path
          d="M46 84 C44 97, 44 113, 52 118 L88 118 C96 113, 96 97, 94 84 Z"
          fill="#ffffff"
          stroke="#18181b"
          stroke-width="3.6"
          stroke-linejoin="round"
        />
        <!-- Chest lightning bolt -->
        <path
          d="M68 92 L74 92 L70 98 L75 98 L66 107 L69 100 L65 100 Z"
          fill="#9333ea"
        />
      </g>

      <!-- Hind legs -->
      <g class="idle-hind-legs">
        <ellipse
          cx="46"
          cy="115"
          rx="8"
          ry="6"
          fill="#ffffff"
          stroke="#18181b"
          stroke-width="3.6"
        />
        <ellipse
          cx="94"
          cy="115"
          rx="8"
          ry="6"
          fill="#ffffff"
          stroke="#18181b"
          stroke-width="3.6"
        />
      </g>

      <!-- Front paws -->
      <g class="idle-front-paws">
        <rect
          x="52"
          y="108"
          width="12"
          height="13"
          rx="6"
          fill="#ffffff"
          stroke="#18181b"
          stroke-width="3.6"
        />
        <rect
          x="76"
          y="108"
          width="12"
          height="13"
          rx="6"
          fill="#ffffff"
          stroke="#18181b"
          stroke-width="3.6"
        />
      </g>

      <!-- Head Assembly -->
      <g class="idle-head">
        <!-- Lightning crest -->
        <path
          d="M65 9 L75 9 L70 19 L77 19 L63 32 L67 21 L61 21 Z"
          fill="#9333ea"
          stroke="#18181b"
          stroke-width="3.2"
          stroke-linejoin="round"
        />

        <!-- Left ear -->
        <g class="idle-ear-left">
          <path
            d="M34 46 L30 22 L53 35 Z"
            fill="#ffffff"
            stroke="#18181b"
            stroke-width="3.6"
            stroke-linejoin="round"
          />
          <polygon points="36,41 34,28 47,36" fill="#a855f7" />
        </g>

        <!-- Right ear -->
        <g class="idle-ear-right">
          <path
            d="M106 46 L110 22 L87 35 Z"
            fill="#ffffff"
            stroke="#18181b"
            stroke-width="3.6"
            stroke-linejoin="round"
          />
          <polygon points="104,41 106,28 93,36" fill="#a855f7" />
        </g>

        <!-- Rounded head with cheek tufts -->
        <path
          d="M32 58 C25 56, 25 49, 32 45 C34 37, 45 33, 70 33 C95 33, 106 37, 108 45 C115 49, 115 56, 108 58 C110 75, 98 86, 70 86 C42 86, 30 75, 32 58 Z"
          fill="#ffffff"
          stroke="#18181b"
          stroke-width="3.6"
          stroke-linejoin="round"
        />

        <!-- Black digital face screen -->
        <rect
          x="40"
          y="43"
          width="60"
          height="35"
          rx="16"
          fill="#110f1a"
        />

        <!-- Left eye: Round purple LED circle -->
        <g class="idle-eye-left">
          <circle cx="55" cy="60.5" r="5" fill="#a855f7" />
        </g>

        <!-- Right eye: Round purple LED circle -->
        <g class="idle-eye-right">
          <circle cx="85" cy="60.5" r="5" fill="#a855f7" />
        </g>
      </g>
    </g>
  </svg>
</template>

<style scoped>
.idle-float {
  animation: idle-float 4s ease-in-out infinite;
}

.idle-shadow {
  transform-origin: 70px 126px;
  animation: idle-shadow 4s ease-in-out infinite;
}

.idle-tail {
  transform-origin: 89px 110px;
  animation: idle-tail-sway 3.6s ease-in-out infinite;
}

.idle-ear-left {
  transform-origin: 42px 40px;
  animation: idle-ear-left 5.2s ease-in-out infinite;
}

.idle-ear-right {
  transform-origin: 98px 40px;
  animation: idle-ear-right 5.2s ease-in-out infinite;
}

.idle-eye-left {
  transform-origin: 55px 60.5px;
  animation: idle-blink 4.8s ease-in-out infinite;
}

.idle-eye-right {
  transform-origin: 85px 60.5px;
  animation: idle-blink 4.8s ease-in-out infinite;
}

@keyframes idle-float {
  0%,
  100% {
    transform: translateY(0px);
  }
  50% {
    transform: translateY(-3px);
  }
}

@keyframes idle-shadow {
  0%,
  100% {
    transform: scaleX(1);
    opacity: 0.9;
  }
  50% {
    transform: scaleX(0.92);
    opacity: 0.65;
  }
}

@keyframes idle-tail-sway {
  0%,
  100% {
    transform: rotate(0deg);
  }
  50% {
    transform: rotate(7deg);
  }
}

@keyframes idle-ear-left {
  0%,
  82%,
  100% {
    transform: rotate(0deg);
  }
  88% {
    transform: rotate(-5deg);
  }
  94% {
    transform: rotate(2deg);
  }
}

@keyframes idle-ear-right {
  0%,
  82%,
  100% {
    transform: rotate(0deg);
  }
  88% {
    transform: rotate(5deg);
  }
  94% {
    transform: rotate(-2deg);
  }
}

@keyframes idle-blink {
  0%,
  90%,
  100% {
    transform: scaleY(1);
  }
  94% {
    transform: scaleY(0.1);
  }
  97% {
    transform: scaleY(1);
  }
}

@media (prefers-reduced-motion: reduce) {
  .idle-float,
  .idle-shadow,
  .idle-tail,
  .idle-ear-left,
  .idle-ear-right,
  .idle-eye-left,
  .idle-eye-right {
    animation: none;
  }
}
</style>
