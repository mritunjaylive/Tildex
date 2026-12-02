import { convertFileSrc } from "@tauri-apps/api/core";

/**
 * Add language label header + one-click Copy button to rendered code blocks.
 * Runs after Mermaid rendering so mermaid blocks are already converted to SVGs.
 */
export function enhanceCodeBlocks(container: HTMLElement): void {
  const pres = container.querySelectorAll<HTMLElement>("pre");
  for (const pre of pres) {
    if (pre.parentElement?.classList.contains("code-block-wrapper")) continue;
    if (pre.classList.contains("mermaid-error")) continue;

    const codeEl = pre.querySelector("code");
    const classSource = `${pre.className} ${codeEl?.className ?? ""}`;
    const langMatch = classSource.match(/language-([a-zA-Z0-9_+-]+)/);
    const lang = langMatch ? langMatch[1] : "";
    if (lang.toLowerCase() === "mermaid") continue;

    const wrapper = document.createElement("div");
    wrapper.className = "code-block-wrapper";

    const header = document.createElement("div");
    header.className = "code-block-header";

    const label = document.createElement("span");
    label.className = "code-lang";
    label.textContent = lang || "text";

    const copyBtn = document.createElement("button");
    copyBtn.type = "button";
    copyBtn.className = "code-copy-btn";
    copyBtn.textContent = "Copy";
    copyBtn.setAttribute("aria-label", "Copy code to clipboard");

    copyBtn.addEventListener("click", (e) => {
      e.stopPropagation();
      const text = codeEl?.textContent ?? pre.textContent ?? "";
      navigator.clipboard?.writeText(text).then(() => {
        copyBtn.textContent = "Copied!";
        copyBtn.classList.add("copied");
        setTimeout(() => {
          copyBtn.textContent = "Copy";
          copyBtn.classList.remove("copied");
        }, 1500);
      }).catch(() => {});
    });

    header.appendChild(label);
    header.appendChild(copyBtn);

    pre.parentNode?.insertBefore(wrapper, pre);
    wrapper.appendChild(header);
    wrapper.appendChild(pre);
  }
}

/**
 * Ensure unique heading IDs and populate any `[[TOC]]` (`<nav class="markdown-toc" data-toc="true">`) elements.
 */
export function enhanceHeadingsAndToc(container: HTMLElement): void {
  const seen = new Map<string, number>();
  const headings = Array.from(
    container.querySelectorAll<HTMLHeadingElement>("h1[id], h2[id], h3[id], h4[id], h5[id], h6[id]")
  );

  const tocEntries: { level: number; id: string; text: string }[] = [];

  for (const heading of headings) {
    let baseId = heading.id || "section";
    const count = seen.get(baseId) ?? 0;
    seen.set(baseId, count + 1);
    const finalId = count === 0 ? baseId : `${baseId}-${count}`;
    if (heading.id !== finalId) {
      heading.id = finalId;
      const anchor = heading.querySelector<HTMLAnchorElement>("a.heading-anchor");
      if (anchor) anchor.setAttribute("href", `#${finalId}`);
    }

    const level = parseInt(heading.tagName.slice(1), 10) || 1;
    // Extract clean heading text without the `#` anchor link
    const clone = heading.cloneNode(true) as HTMLElement;
    clone.querySelectorAll(".heading-anchor").forEach((el) => el.remove());
    const text = (clone.textContent ?? "").trim();
    if (text) {
      tocEntries.push({ level, id: finalId, text });
    }
  }

  const tocNavs = container.querySelectorAll<HTMLElement>('.markdown-toc[data-toc="true"]');
  for (const nav of tocNavs) {
    nav.innerHTML = "";
    const title = document.createElement("div");
    title.className = "toc-title";
    title.textContent = "Table of Contents";
    nav.appendChild(title);

    if (tocEntries.length === 0) {
      const empty = document.createElement("div");
      empty.className = "toc-empty";
      empty.textContent = "Add headings to generate a table of contents.";
      nav.appendChild(empty);
      continue;
    }

    const list = document.createElement("ul");
    list.className = "toc-list";
    for (const item of tocEntries) {
      const li = document.createElement("li");
      li.className = `toc-level-${item.level}`;
      const a = document.createElement("a");
      a.href = `#${item.id}`;
      a.textContent = item.text;
      li.appendChild(a);
      list.appendChild(li);
    }
    nav.appendChild(list);
  }
}

/**
 * Enable task list checkboxes in preview, remove bullet markers cleanly,
 * and tag each with its 0-based index within its [data-block-index] section.
 */
export function enhanceCheckboxes(container: HTMLElement): void {
  const sections = container.querySelectorAll<HTMLElement>("[data-block-index]");
  if (sections.length > 0) {
    for (const section of sections) {
      const checkboxes = section.querySelectorAll<HTMLInputElement>('input[type="checkbox"]');
      checkboxes.forEach((cb, idx) => {
        cb.disabled = false;
        cb.dataset.taskIndex = String(idx);
        cb.closest("li")?.classList.add("task-list-item");
        cb.closest("ul, ol")?.classList.add("contains-task-list");
      });
    }
  } else {
    container.querySelectorAll<HTMLInputElement>('input[type="checkbox"]').forEach((cb) => {
      cb.closest("li")?.classList.add("task-list-item");
      cb.closest("ul, ol")?.classList.add("contains-task-list");
    });
  }
}

/**
 * Resolve relative image paths against the open document's folder via Tauri's asset protocol.
 */
export function resolvePreviewImages(container: HTMLElement, docFilePath?: string | null): void {
  const imgs = container.querySelectorAll<HTMLImageElement>("img[src]");
  for (const img of imgs) {
    const rawSrc = img.getAttribute("src") ?? "";
    if (
      !rawSrc ||
      /^(https?:|data:|asset:|blob:|tauri:|\/)/i.test(rawSrc) ||
      /^[a-zA-Z]:[\\/]/.test(rawSrc)
    ) {
      if (/^[a-zA-Z]:[\\/]/.test(rawSrc)) {
        img.src = convertFileSrc(rawSrc);
      }
      continue;
    }

    if (!docFilePath) continue;
    const sep = docFilePath.includes("\\") ? "\\" : "/";
    const lastSep = Math.max(docFilePath.lastIndexOf("/"), docFilePath.lastIndexOf("\\"));
    if (lastSep < 0) continue;
    const dir = docFilePath.slice(0, lastSep);
    const cleaned = rawSrc.replace(/^\.\//, "").replace(/\//g, sep);
    img.src = convertFileSrc(`${dir}${sep}${cleaned}`);
  }
}
