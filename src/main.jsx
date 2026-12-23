import React from "react";
import { createRoot } from "react-dom/client";
import { createTheme, MantineProvider } from "@mantine/core";
import "@mantine/core/styles.css";
import "./global.css";
import App from "./App.jsx";
// Every control is 36px high. Text has four sizes: 13 (xs), 14 (sm), 18 (lg) and 28 (xl).
const theme = createTheme({
  fontFamily: "Barlow, Segoe UI, system-ui, sans-serif",
  fontSizes: { xs: "13px", sm: "14px", md: "14px", lg: "18px", xl: "28px" },
  spacing: { xs: "8px", sm: "12px", md: "16px", lg: "24px", xl: "32px" },
  radius: { xs: "2px", sm: "4px", md: "6px", lg: "8px", xl: "16px" },
  defaultRadius: "md",
  primaryColor: "ink",
  // Dark text on light buttons.
  autoContrast: true,
  black: "#1b1b1a",
  colors: {
    gray: [
      "#f2f2f0",
      "#e4e4e1",
      "#d6d6d3",
      "#c2c2be",
      "#a8a8a4",
      "#80807c",
      "#5c5c59",
      "#4a4a48",
      "#383837",
      "#2c2c2b",
    ],
    ink: [...Array(9).fill("#f2f2f0"), "#d6d6d3"],
    dark: [
      "#f2f2f0",
      "#d6d6d3",
      "#a8a8a4",
      "#80807c",
      "#4a4a48",
      "#383837",
      "#2c2c2b",
      "#232322",
      "#1b1b1a",
      "#141413",
    ],
  },
  components: {
    ActionIcon: {
      defaultProps: { size: 36, variant: "subtle", color: "gray" },
    },
    Alert: {
      defaultProps: { color: "gray" },
      styles: {
        root: { padding: "12px 16px" },
        closeButton: { marginInlineStart: "12px" },
      },
    },
    ColorInput: {
      defaultProps: {
        eyeDropperButtonProps: { "aria-label": "Pick a color from the screen" },
      },
      styles: { input: { textTransform: "uppercase" } },
    },
    // Mantine's preset swatches come out slightly taller than wide.
    ColorPicker: {
      styles: { swatch: { height: "auto", paddingBottom: 0, aspectRatio: 1 } },
    },
    ColorSwatch: { defaultProps: { radius: "sm", withShadow: false } },
    InputWrapper: { styles: { error: { fontSize: "13px" } } },
    Modal: {
      defaultProps: { closeButtonProps: { "aria-label": "Close" } },
      styles: { title: { fontSize: "18px", fontWeight: 600 } },
    },
    Progress: { defaultProps: { size: 4 } },
    SegmentedControl: {
      defaultProps: { withItemsBorders: false },
      vars: () => ({ root: { "--sc-padding": "3px 10px" } }),
    },
    Tabs: { styles: { tab: { height: 36 } } },
  },
});
createRoot(document.getElementById("root")).render(
  <MantineProvider theme={theme} forceColorScheme="dark">
    <App />
  </MantineProvider>,
);
