import React from "react";
import { createRoot } from "react-dom/client";
import { createTheme, MantineProvider } from "@mantine/core";
import "@mantine/core/styles.css";
import "./global.css";
import App from "./App.jsx";
const theme = createTheme({
  fontFamily: "Inter, Segoe UI, system-ui, sans-serif",
  primaryColor: "lime",
  defaultRadius: "md",
  colors: {
    dark: [
      "#edf2ef",
      "#c4ccc8",
      "#9ca8a5",
      "#7c8985",
      "#596660",
      "#373f3b",
      "#262c29",
      "#1e2421",
      "#181d1a",
      "#111512",
    ],
  },
  components: {
    Button: { defaultProps: { radius: "md" } },
    Paper: { defaultProps: { radius: "lg" } },
    Switch: { defaultProps: { color: "lime" } },
  },
});
createRoot(document.getElementById("root")).render(
  <MantineProvider theme={theme} forceColorScheme="dark">
    <App />
  </MantineProvider>,
);
