<template>
  <main class="flyout">
    <h1>Herramientas</h1>
  </main>
</template>

<style>
:root {
  font-family: "Segoe UI Variable", "Segoe UI", sans-serif;
  font-size: 14px;
  color: #1a1a1a;
  background-color: #f3f3f3;
}

html,
body {
  margin: 0;
  height: 100%;
  overflow: hidden;
}

.flyout {
  box-sizing: border-box;
  height: 100%;
  padding: 16px;
}

h1 {
  margin: 0;
  font-size: 1rem;
  font-weight: 600;
}

@media (prefers-color-scheme: dark) {
  :root {
    color: #f3f3f3;
    background-color: #202020;
  }
}
</style>
