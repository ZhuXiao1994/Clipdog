# 列表元数据与悬停预览 Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 在标准区和常用区的表格中清晰展示时间、来源，并让截断内容可通过鼠标悬停查看全文。

**Architecture:** 保留现有数据结构和两个独立滚动区域，仅调整 `main-view.ts` 的表格语义与 `polish.css` 的列对齐。完整文本通过 HTML `title` 属性提供原生悬停提示，不引入新组件或依赖。

**Tech Stack:** TypeScript、原生 DOM、CSS、Vitest、Vite。

## Global Constraints

- 不修改数据库 schema 和 Rust API。
- 标准区显示时间；常用区显示加入时间和来源。
- 表头与数据单元格水平居中，内容保持单行省略。
- 鼠标悬停内容时显示完整文本。

---

### Task 1: Add rendering regression coverage

**Files:**
- Modify: `src/views/main-view.ts`
- Test: `src/state.test.ts`

- [ ] **Step 1: Write the failing test** — expose a small `contentTitle` helper and assert it preserves the complete text in an HTML-safe title value.
- [ ] **Step 2: Run the focused test** — `npm test -- --run src/state.test.ts`; expected failure because the helper is not exported.
- [ ] **Step 3: Implement the minimal helper** — add the escaped title helper and use it on history and pinned content cells.
- [ ] **Step 4: Run the focused test** — verify the new assertion and existing tests pass.

### Task 2: Align metadata columns and centered text

**Files:**
- Modify: `src/views/main-view.ts`
- Modify: `src/polish.css`

- [ ] **Step 1: Update table labels and cells** — keep standard columns as 选择/时间/内容 and frequent columns as 选择/加入时间/来源/内容, with title attributes on content cells.
- [ ] **Step 2: Update CSS alignment** — center table headers, time/source cells, and content cells; retain ellipsis and independent scrolling.
- [ ] **Step 3: Run all verification** — `npm test -- --run`, `npm run build`, and `git diff --check`.
- [ ] **Step 4: Commit** — `git add ...; git commit -m "feat: improve list metadata and hover preview"`.
