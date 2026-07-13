import { defineConfig } from "vitepress";

export default defineConfig({
  lang: "en-US",
  title: "Rust Web3 Security Bootcamp",
  titleTemplate: ":title · Rust Web3 Security Bootcamp",
  description:
    "A security-first path from Rust fundamentals to independent Web3 smart-contract audits.",
  base: "/Rust-Web3/",
  lastUpdated: true,
  sitemap: {
    hostname: "https://adeshkolte.github.io/Rust-Web3/",
  },
  head: [
    ["link", { rel: "icon", type: "image/svg+xml", href: "/Rust-Web3/course-mark.svg" }],
    ["meta", { name: "theme-color", content: "#07111f" }],
    ["meta", { property: "og:type", content: "website" }],
    ["meta", { property: "og:title", content: "Rust Web3 Security Bootcamp" }],
    [
      "meta",
      {
        property: "og:description",
        content: "Learn Rust by predicting, breaking, proving and reporting real security failures.",
      },
    ],
  ],
  markdown: {
    lineNumbers: true,
  },
  themeConfig: {
    logo: "/course-mark.svg",
    siteTitle: "Rust Web3 Security",
    nav: [
      { text: "Learn", link: "/STUDY-SCHEDULE" },
      { text: "Practice", link: "/practice/exercises" },
      { text: "Playbooks", link: "/book/05-platform-playbooks" },
      { text: "Dashboard", link: "/dashboard" },
    ],
    sidebar: [
      {
        text: "Start here",
        items: [
          { text: "Course home", link: "/" },
          { text: "Progress dashboard", link: "/dashboard" },
          { text: "Study schedule", link: "/STUDY-SCHEDULE" },
          { text: "Course map", link: "/book/00-course-map" },
          { text: "Setup & diagnostic", link: "/book/01-setup-and-study-system" },
        ],
      },
      {
        text: "Phase 1 · Rust foundations",
        collapsed: false,
        items: [
          { text: "Weeks 1–3 · Rust core", link: "/book/02-rust-core" },
          { text: "Interactive exercises", link: "/practice/exercises" },
          { text: "Runnable audit labs", link: "/practice/labs" },
        ],
      },
      {
        text: "Phase 2 · Secure Rust",
        collapsed: true,
        items: [
          { text: "Weeks 4–8 · Advanced Rust", link: "/book/03-advanced-rust-security" },
          { text: "Testing & tooling", link: "/book/07-testing-and-tooling" },
        ],
      },
      {
        text: "Phase 3 · Web3 models",
        collapsed: true,
        items: [
          { text: "Platform playbooks", link: "/book/05-platform-playbooks" },
          { text: "Vulnerability field guide", link: "/book/06-vulnerability-field-guide" },
          { text: "Twelve mini-audits", link: "/portfolio/MINI-AUDITS" },
        ],
      },
      {
        text: "Phase 4 · Professional auditing",
        collapsed: true,
        items: [
          { text: "Audit method", link: "/book/04-audit-method" },
          { text: "Testing strategy", link: "/book/07-testing-and-tooling" },
          { text: "Audit templates", link: "/resources/templates" },
        ],
      },
      {
        text: "Phase 5 · Capstones",
        collapsed: true,
        items: [
          { text: "Capstones & readiness", link: "/book/08-capstones-and-readiness" },
          { text: "Portfolio workspace", link: "/portfolio/README" },
          { text: "Reference & answers", link: "/book/09-reference-and-answer-guide" },
        ],
      },
      {
        text: "Course resources",
        collapsed: true,
        items: [
          { text: "Course manifest", link: "/COURSE-MANIFEST" },
          { text: "GitHub repository", link: "https://github.com/adeshkolte/Rust-Web3" },
        ],
      },
    ],
    outline: {
      level: [2, 3],
      label: "On this page",
    },
    search: {
      provider: "local",
      options: {
        detailedView: true,
      },
    },
    socialLinks: [
      { icon: "github", link: "https://github.com/adeshkolte/Rust-Web3" },
    ],
    editLink: {
      pattern: "https://github.com/adeshkolte/Rust-Web3/edit/main/:path",
      text: "Improve this lesson on GitHub",
    },
    docFooter: {
      prev: "Previous lesson",
      next: "Next lesson",
    },
    footer: {
      message: "Security is learned by proving what breaks.",
      copyright: "Released under the MIT License.",
    },
  },
});
