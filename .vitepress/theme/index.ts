import DefaultTheme from "vitepress/theme";
import type { Theme } from "vitepress";
import CourseOverview from "./components/CourseOverview.vue";
import CourseProgress from "./components/CourseProgress.vue";
import ExerciseBrowser from "./components/ExerciseBrowser.vue";
import "./custom.css";

export default {
  extends: DefaultTheme,
  enhanceApp({ app }) {
    app.component("CourseOverview", CourseOverview);
    app.component("CourseProgress", CourseProgress);
    app.component("ExerciseBrowser", ExerciseBrowser);
  },
} satisfies Theme;
