/* Variance static site interactions (vanilla JS, zero dependencies). */
(function () {
  "use strict";

  const root = document.documentElement;

  /* ---------------- Theme toggle (light by default) ---------------- */
  const themeBtn = document.querySelector("[data-theme-toggle]");

  /* The links to the version for the browser open it in the theme of the site. */
  function themeAppLinks() {
    const dark = root.getAttribute("data-theme") === "dark";
    document.querySelectorAll("[data-app-link]").forEach((a) => {
      const href = (a.getAttribute("href") || "").replace("&theme=dark", "");
      a.setAttribute("href", dark ? `${href}&theme=dark` : href);
    });
  }
  themeAppLinks();

  if (themeBtn) {
    themeBtn.addEventListener("click", () => {
      const next = root.getAttribute("data-theme") === "dark" ? "light" : "dark";
      root.setAttribute("data-theme", next);
      themeAppLinks();
      try {
        localStorage.setItem("variance-theme", next);
      } catch (_) {}
    });
  }

  /* ---------------- Mobile navigation ---------------- */
  const navToggle = document.querySelector("[data-nav-toggle]");
  const mainNav = document.querySelector(".main-nav");
  if (navToggle && mainNav) {
    navToggle.addEventListener("click", () => {
      const open = mainNav.classList.toggle("is-open");
      navToggle.setAttribute("aria-expanded", String(open));
    });
  }

  /* ---------------- Hero 21s demo.gif toggle ---------------- */
  const demoBtn = document.querySelector("[data-demo-toggle]");
  const heroFrame = document.querySelector("[data-hero-frame]");
  if (demoBtn && heroFrame) {
    const labelPlay = demoBtn.getAttribute("data-label-play") || "Play demo";
    const labelStop = demoBtn.getAttribute("data-label-stop") || "Back to screenshot";
    demoBtn.addEventListener("click", () => {
      const playing = heroFrame.classList.toggle("is-demo");
      const gif = heroFrame.querySelector(".shot-demo");
      if (playing && gif && !gif.getAttribute("src")) {
        gif.setAttribute("src", gif.getAttribute("data-src") || "");
      }
      demoBtn.textContent = playing ? labelStop : labelPlay;
      demoBtn.setAttribute("aria-pressed", String(playing));
    });
  }

  /* ---------------- Variance running in the hero frame ---------------- */
  const launch = document.querySelector("[data-app-launch]");
  if (launch && heroFrame) {
    const caption = document.querySelector("[data-hero-caption]");
    const fullBtn = document.querySelector("[data-app-fullscreen]");
    const closeBtn = document.querySelector("[data-app-close]");
    const stillCaption = caption ? caption.textContent : "";

    function setLive(live) {
      heroFrame.classList.toggle("is-live", live);
      if (demoBtn) demoBtn.hidden = live;
      if (fullBtn) fullBtn.hidden = !live || !heroFrame.requestFullscreen;
      if (closeBtn) closeBtn.hidden = !live;
      if (caption) caption.textContent = live ? caption.getAttribute("data-live-caption") : stillCaption;
    }

    launch.addEventListener("click", (e) => {
      // Too narrow for the application, or another tab asked for: the link does its work.
      if (heroFrame.clientWidth < 760 || e.ctrlKey || e.metaKey || e.shiftKey) return;
      e.preventDefault();
      const frame = document.createElement("iframe");
      frame.className = "stage-app";
      frame.title = launch.getAttribute("data-frame-title") || "Variance";
      frame.allow = "clipboard-read; clipboard-write; fullscreen";
      frame.src = launch.getAttribute("href");
      frame.addEventListener("load", () => frame.focus({ preventScroll: true }));
      heroFrame.appendChild(frame);
      setLive(true);
      heroFrame.scrollIntoView({ block: "center" });
    });

    if (fullBtn) {
      fullBtn.addEventListener("click", () => {
        const frame = heroFrame.querySelector(".stage-app");
        if (frame) frame.requestFullscreen().then(() => frame.focus(), () => {});
      });
    }

    if (closeBtn) {
      closeBtn.addEventListener("click", () => {
        const frame = heroFrame.querySelector(".stage-app");
        if (frame) frame.remove();
        setLive(false);
      });
    }
  }

  /* ---------------- Lightbox for inspecting screenshots full-size ---------------- */
  const lightbox = document.getElementById("lightbox");
  if (lightbox) {
    const lbImg = lightbox.querySelector("img");
    const lbCap = lightbox.querySelector("[data-lb-caption]");
    const lbClose = lightbox.querySelector("[data-lb-close]");

    function openLightbox(src, alt, caption) {
      if (!src) return;
      lbImg.src = src;
      lbImg.alt = alt || "";
      lbCap.textContent = caption || alt || "";
      lightbox.classList.add("is-open");
      lightbox.setAttribute("aria-hidden", "false");
      lbClose.focus();
    }

    function closeLightbox() {
      lightbox.classList.remove("is-open");
      lightbox.setAttribute("aria-hidden", "true");
    }

    document.addEventListener("click", (e) => {
      const trigger = e.target.closest("[data-lightbox]");
      if (!trigger) return;
      let img = null;
      if (trigger.classList.contains("shot-theme-aware")) {
        const dark = root.getAttribute("data-theme") === "dark";
        img = trigger.querySelector(dark ? ".shot-dark" : ".shot-light");
      }
      img = img || trigger.querySelector("img");
      if (!img) return;
      const caption = trigger.getAttribute("data-caption") || img.alt || "";
      openLightbox(img.currentSrc || img.src, img.alt, caption);
    });

    lbClose.addEventListener("click", closeLightbox);
    lightbox.addEventListener("click", (e) => {
      if (e.target === lightbox) closeLightbox();
    });
    document.addEventListener("keydown", (e) => {
      if (e.key === "Escape" && lightbox.classList.contains("is-open")) {
        closeLightbox();
      }
    });
  }

  /* ---------------- Code viewer tabs ---------------- */
  document.querySelectorAll("[data-code-box]").forEach((box) => {
    const tabs = Array.from(box.querySelectorAll("[data-code-tab]"));
    const panels = Array.from(box.querySelectorAll("[data-code-panel]"));
    tabs.forEach((tab, i) => {
      tab.addEventListener("click", () => {
        tabs.forEach((t, j) => t.setAttribute("aria-selected", String(i === j)));
        panels.forEach((p, j) => p.classList.toggle("is-active", i === j));
      });
    });
  });

  /* ---------------- Copy to clipboard ---------------- */
  document.querySelectorAll("[data-copy-target]").forEach((btn) => {
    btn.addEventListener("click", async () => {
      const sel = btn.getAttribute("data-copy-target");
      let text = "";
      if (sel === "@active-code") {
        const box = btn.closest("[data-code-box]");
        const active = box && box.querySelector(".code-panel.is-active");
        text = active ? active.textContent || "" : "";
      } else {
        const el = document.querySelector(sel);
        text = el ? el.textContent || "" : "";
      }
      if (!text.trim()) return;
      const orig = btn.textContent;
      const done = btn.getAttribute("data-copied") || "Copied";
      try {
        await navigator.clipboard.writeText(text.trim());
        btn.textContent = done;
        setTimeout(() => {
          btn.textContent = orig;
        }, 1500);
      } catch (_) {}
    });
  });

  /* ---------------- OS detection for direct 1-click download ---------------- */
  function detectOS() {
    const ua = (navigator.userAgent || "").toLowerCase();
    // Phones and tablets name Linux or Mac OS too, but no package is for them.
    const tablet = ua.includes("macintosh") && navigator.maxTouchPoints > 1;
    if (tablet || /android|iphone|ipad|mobile/.test(ua)) return null;
    const plat = ((navigator.userAgentData && navigator.userAgentData.platform) || navigator.platform || "").toLowerCase();
    if (plat.includes("win") || ua.includes("windows")) return "windows";
    if (plat.includes("mac") || ua.includes("mac os") || ua.includes("macintosh")) return "macos";
    if (plat.includes("linux") || ua.includes("linux")) return "linux";
    return null;
  }

  const os = detectOS();
  if (os) {
    document.querySelectorAll(`[data-os-card="${os}"]`).forEach((card) => {
      card.classList.add("is-recommended");
    });
    const heroCta = document.querySelector("[data-os-direct-dl]");
    if (heroCta) {
      const label = heroCta.getAttribute(`data-label-${os}`);
      const href = heroCta.getAttribute(`data-href-${os}`);
      if (label) {
        const span = heroCta.querySelector("span");
        if (span) span.textContent = label;
      }
      if (href) heroCta.setAttribute("href", href);
    }
  }

  /* ---------------- Validation table switcher & live filter ---------------- */
  const valRoot = document.querySelector("[data-validation-tables]");
  if (valRoot) {
    const tabs = Array.from(valRoot.querySelectorAll("[data-val-tab]"));
    const panes = Array.from(valRoot.querySelectorAll("[data-val-pane]"));
    const filterInput = valRoot.querySelector("[data-val-filter]");

    tabs.forEach((tab, i) => {
      tab.addEventListener("click", () => {
        tabs.forEach((t, j) => t.setAttribute("aria-selected", String(i === j)));
        panes.forEach((p, j) => p.classList.toggle("is-active", i === j));
      });
    });

    if (filterInput) {
      filterInput.addEventListener("input", () => {
        const q = filterInput.value.trim().toLowerCase();
        valRoot.querySelectorAll("tbody tr").forEach((tr) => {
          const hay = (tr.textContent || "").toLowerCase();
          tr.style.display = !q || hay.includes(q) ? "" : "none";
        });
      });
    }
  }

  /* ---------------- Guide: mobile TOC, progress bar, outline spy & search ---------------- */
  const guideSidebar = document.querySelector(".guide-sidebar");
  const tocBtn = document.querySelector("[data-toc-toggle]");
  if (guideSidebar && tocBtn) {
    tocBtn.addEventListener("click", () => {
      const open = guideSidebar.classList.toggle("is-open");
      tocBtn.setAttribute("aria-expanded", String(open));
    });
    document.addEventListener("click", (e) => {
      if (
        guideSidebar.classList.contains("is-open") &&
        !guideSidebar.contains(e.target) &&
        !tocBtn.contains(e.target)
      ) {
        guideSidebar.classList.remove("is-open");
        tocBtn.setAttribute("aria-expanded", "false");
      }
    });
  }

  const progressBar = document.querySelector(".reading-progress");
  if (progressBar) {
    const updateProgress = () => {
      const doc = document.documentElement;
      const max = doc.scrollHeight - window.innerHeight;
      const pct = max > 0 ? Math.min(100, Math.max(0, (window.scrollY / max) * 100)) : 0;
      progressBar.style.width = `${pct.toFixed(2)}%`;
    };
    window.addEventListener("scroll", updateProgress, { passive: true });
    updateProgress();
  }

  const outlineLinks = Array.from(document.querySelectorAll(".outline-list a"));
  if (outlineLinks.length > 0 && "IntersectionObserver" in window) {
    const headingMap = new Map();
    outlineLinks.forEach((a) => {
      const id = (a.getAttribute("href") || "").slice(1);
      const h = id && document.getElementById(id);
      if (h) headingMap.set(h, a);
    });
    const observer = new IntersectionObserver(
      (entries) => {
        entries.forEach((entry) => {
          if (entry.isIntersecting) {
            outlineLinks.forEach((a) => a.classList.remove("is-active"));
            const link = headingMap.get(entry.target);
            if (link) link.classList.add("is-active");
          }
        });
      },
      { rootMargin: "-72px 0px -70% 0px", threshold: 0 }
    );
    headingMap.forEach((_, h) => observer.observe(h));
  }

  const searchInput = document.querySelector("[data-guide-search]");
  const searchClear = document.querySelector("[data-guide-search-clear]");
  const searchResults = document.querySelector("[data-guide-search-results]");
  const guideArticle = document.querySelector("[data-guide-article]");

  if (searchInput && searchResults && guideArticle) {
    const indexUrl = searchInput.getAttribute("data-index-url");
    const chapterBase = searchInput.getAttribute("data-chapter-base") || "";
    const msgEmpty = searchInput.getAttribute("data-msg-empty") || "No results";
    const msgHint = searchInput.getAttribute("data-msg-hint") || "";
    const msgCount = searchInput.getAttribute("data-msg-count") || "{n} results";
    let indexPromise = null;

    function norm(s) {
      return s
        .normalize("NFD")
        .replace(/[\u0300-\u036f]/g, "")
        .toLowerCase();
    }

    function esc(s) {
      return s.replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]));
    }

    function loadIndex() {
      if (!indexPromise) {
        indexPromise = fetch(indexUrl).then((r) => (r.ok ? r.json() : []));
      }
      return indexPromise;
    }

    function buildExcerpt(raw, queryNorm) {
      const normalized = norm(raw);
      const idx = normalized.indexOf(queryNorm);
      if (idx === -1) return esc(raw.slice(0, 170));
      const start = Math.max(0, idx - 65);
      const end = Math.min(raw.length, idx + queryNorm.length + 115);
      const prefix = start > 0 ? "..." : "";
      const suffix = end < raw.length ? "..." : "";
      return (
        prefix +
        esc(raw.slice(start, idx)) +
        "<mark>" +
        esc(raw.slice(idx, idx + queryNorm.length)) +
        "</mark>" +
        esc(raw.slice(idx + queryNorm.length, end)) +
        suffix
      );
    }

    async function runSearch() {
      const q = searchInput.value.trim();
      if (searchClear) searchClear.classList.toggle("is-visible", q.length > 0);
      if (!q) {
        searchResults.classList.remove("is-active");
        guideArticle.style.display = "";
        return;
      }
      guideArticle.style.display = "none";
      searchResults.classList.add("is-active");
      if (q.length < 2) {
        searchResults.innerHTML = `<p class="section-lead">${esc(msgHint)}</p>`;
        return;
      }
      const items = await loadIndex();
      const qn = norm(q);
      const hits = [];
      for (const ch of items) {
        for (const sec of ch.s) {
          if (norm(`${ch.t} ${sec.h} ${sec.x}`).includes(qn)) {
            hits.push({ ch, sec });
            if (hits.length >= 60) break;
          }
        }
        if (hits.length >= 60) break;
      }
      if (hits.length === 0) {
        searchResults.innerHTML = `<p class="section-lead">${esc(msgEmpty)}</p>`;
        return;
      }
      let html = `<p class="chapter-crumb">${esc(msgCount.replace("{n}", String(hits.length)))}</p>`;
      let lastFile = "";
      for (const { ch, sec } of hits) {
        if (ch.f !== lastFile) {
          lastFile = ch.f;
          html += `<div class="search-group-head"><span class="search-group-badge">${esc(ch.n)}</span><span>${esc(ch.t)}</span></div>`;
        }
        const href = `${chapterBase}${ch.f}/${sec.a ? "#" + sec.a : ""}`;
        const secLabel = sec.h ? `<div class="search-hit-sec">${esc(sec.h)}</div>` : "";
        html += `<a class="search-hit" href="${esc(href)}">${secLabel}<div class="search-hit-excerpt">${buildExcerpt(sec.x, qn)}</div></a>`;
      }
      searchResults.innerHTML = html;
    }

    searchInput.addEventListener("input", runSearch);
    if (searchClear) {
      searchClear.addEventListener("click", () => {
        searchInput.value = "";
        runSearch();
        searchInput.focus();
      });
    }
  }
})();
