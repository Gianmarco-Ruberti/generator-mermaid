// Page d'état : version du service, dernier commit, dernière release et CI.
// Les données locales viennent du serveur ; le reste de l'API publique GitHub,
// appelée par le navigateur (aucun jeton, donc quota anonyme limité).
(function () {
  "use strict";

  const OWNER = "Gianmarco-Ruberti";
  const REPO = "generator-mermaid";
  const GH_API = "https://api.github.com/repos/" + OWNER + "/" + REPO;
  // Cinq minutes : soixante requêtes par heure pour une IP anonyme, ce délai
  // laisse de la marge même avec plusieurs onglets ouverts.
  const REFRESH_MS = 5 * 60 * 1000;

  const elements = {
    refresh: document.getElementById("refresh"),
    service: document.getElementById("service-facts"),
    commit: document.getElementById("commit-facts"),
    release: document.getElementById("release-facts"),
    ci: document.getElementById("ci-facts"),
    repo: document.getElementById("repo-facts"),
    next: document.getElementById("next-check"),
    last: document.getElementById("last-check"),
    quota: document.getElementById("quota"),
    error: document.getElementById("erreur")
  };

  let nextCheckAt = 0;
  let countdownTimer = null;

  /* ------------------------------------------------------------------ */
  /* Mise en forme                                                       */
  /* ------------------------------------------------------------------ */

  function formatDate(value) {
    if (!value) {
      return "";
    }
    const date = new Date(value);
    if (Number.isNaN(date.getTime())) {
      return "";
    }
    return date.toLocaleString("fr-FR", { dateStyle: "medium", timeStyle: "short" });
  }

  /** « il y a 3 jours », « dans 2 minutes ». */
  function formatRelative(value) {
    const date = new Date(value);
    if (!value || Number.isNaN(date.getTime())) {
      return "";
    }
    const format = new Intl.RelativeTimeFormat("fr", { numeric: "auto" });
    const seconds = (date.getTime() - Date.now()) / 1000;
    const steps = [
      ["year", 31536000],
      ["month", 2592000],
      ["day", 86400],
      ["hour", 3600],
      ["minute", 60],
      ["second", 1]
    ];
    for (const [unit, size] of steps) {
      if (Math.abs(seconds) >= size || unit === "second") {
        return format.format(Math.round(seconds / size), unit);
      }
    }
    return "";
  }

  /** « 2 j 4 h 12 min 3 s », les unités vides étant ignorées. */
  function formatDuration(totalSeconds) {
    let left = Math.max(0, Math.floor(totalSeconds));
    const parts = [];
    const units = [
      ["j", 86400],
      ["h", 3600],
      ["min", 60],
      ["s", 1]
    ];
    for (const [label, size] of units) {
      if (left >= size || label === "s") {
        parts.push(Math.floor(left / size) + " " + label);
        left %= size;
        if (parts.length === 3) {
          break;
        }
      }
    }
    return parts.join(" ");
  }

  function formatStatus(status, conclusion) {
    if (status !== "completed") {
      const enCours = {
        queued: "en attente",
        in_progress: "en cours",
        requested: "demandé",
        waiting: "en attente"
      };
      return enCours[status] || status;
    }
    const finitions = {
      success: "réussi",
      failure: "échec",
      cancelled: "annulé",
      skipped: "ignoré",
      timed_out: "expiré",
      neutral: "sans verdict"
    };
    return finitions[conclusion] || conclusion || "terminé";
  }

  function formatSize(kilobytes) {
    if (typeof kilobytes !== "number") {
      return "";
    }
    return kilobytes >= 1024
      ? (kilobytes / 1024).toFixed(1).replace(".", ",") + " Mo"
      : kilobytes + " Ko";
  }

  /** Remplit une liste de définitions ; les valeurs vides sont ignorées. */
  function fillFacts(target, rows) {
    target.replaceChildren();
    rows.forEach(function (row) {
      if (row.value === undefined || row.value === null || row.value === "") {
        return;
      }
      const item = document.createElement("div");
      const term = document.createElement("dt");
      term.textContent = row.label;
      const value = document.createElement("dd");
      if (row.link) {
        const link = document.createElement("a");
        link.href = row.link;
        link.textContent = row.value;
        link.rel = "noreferrer";
        value.appendChild(link);
      } else {
        value.textContent = row.value;
      }
      item.append(term, value);
      target.appendChild(item);
    });
    if (target.childElementCount === 0) {
      const item = document.createElement("div");
      const term = document.createElement("dt");
      term.textContent = "État";
      const value = document.createElement("dd");
      value.className = "vide";
      value.textContent = "indisponible";
      item.append(term, value);
      target.appendChild(item);
    }
  }

  /* ------------------------------------------------------------------ */
  /* Appels réseau                                                       */
  /* ------------------------------------------------------------------ */

  async function readJson(url, options) {
    const response = await fetch(url, options);
    if (response.status === 404) {
      throw new Error("introuvable");
    }
    if (response.status === 403 || response.status === 429) {
      throw new Error("quota");
    }
    if (!response.ok) {
      throw new Error("http");
    }
    return { corps: await response.json(), entetes: response.headers };
  }

  async function fetchLocalVersion() {
    const { corps } = await readJson("/api/version", { headers: { Accept: "application/json" } });
    return corps;
  }

  function github(path) {
    return readJson(GH_API + path, { headers: { Accept: "application/vnd.github+json" } });
  }

  /* ------------------------------------------------------------------ */
  /* Rendu                                                               */
  /* ------------------------------------------------------------------ */

  function renderService(result, latencyMs) {
    if (result.status !== "fulfilled") {
      fillFacts(elements.service, [{ label: "Serveur", value: "injoignable" }]);
      return;
    }
    const data = result.value;
    const started = data.started_at_unix ? new Date(data.started_at_unix * 1000) : null;
    fillFacts(elements.service, [
      { label: "Version du binaire", value: "v" + data.version },
      { label: "Démarré le", value: started ? formatDate(started.toISOString()) : "" },
      { label: "Disponible depuis", value: formatDuration(data.uptime_seconds || 0) },
      { label: "Latence de la réponse", value: latencyMs + " ms" }
    ]);
  }

  function renderCommit(result) {
    if (result.status !== "fulfilled") {
      fillFacts(elements.commit, [{ label: "Dernier commit", value: "indisponible" }]);
      return;
    }
    const commit = result.value.corps;
    const message = (commit.commit && commit.commit.message ? commit.commit.message : "").split("\n")[0];
    const author = commit.commit && commit.commit.author ? commit.commit.author : {};
    fillFacts(elements.commit, [
      { label: "Identifiant", value: commit.sha ? commit.sha.slice(0, 7) : "", link: commit.html_url },
      { label: "Message", value: message },
      { label: "Auteur", value: author.name || "" },
      { label: "Date", value: formatDate(author.date) },
      { label: "Ancienneté", value: formatRelative(author.date) }
    ]);
  }

  function renderRelease(result) {
    if (result.status !== "fulfilled") {
      const message = result.reason && result.reason.message === "introuvable"
        ? "aucune release publiée"
        : "indisponible";
      fillFacts(elements.release, [{ label: "Dernière release", value: message }]);
      return;
    }
    const release = result.value.corps;
    const assets = Array.isArray(release.assets) ? release.assets : [];
    const downloads = assets.reduce(function (total, asset) {
      return total + (asset.download_count || 0);
    }, 0);
    fillFacts(elements.release, [
      { label: "Version", value: release.tag_name, link: release.html_url },
      { label: "Publiée le", value: formatDate(release.published_at) },
      { label: "Ancienneté", value: formatRelative(release.published_at) },
      { label: "Téléchargements", value: String(downloads) },
      { label: "Archive Linux", value: assets.length > 0 ? assets[0].name : "" }
    ]);
  }

  function renderCi(result) {
    if (result.status !== "fulfilled") {
      fillFacts(elements.ci, [{ label: "Dernier passage", value: "indisponible" }]);
      return;
    }
    const runs = result.value.corps.workflow_runs;
    const run = Array.isArray(runs) ? runs[0] : null;
    if (!run) {
      fillFacts(elements.ci, [{ label: "Dernier passage", value: "aucun" }]);
      return;
    }
    fillFacts(elements.ci, [
      { label: "Workflow", value: run.name },
      { label: "Résultat", value: formatStatus(run.status, run.conclusion) },
      { label: "Déclenché par", value: run.actor ? run.actor.login : "" },
      { label: "Date", value: formatDate(run.created_at) },
      {
        label: "Révision",
        value: run.head_sha ? run.head_sha.slice(0, 7) : "",
        link: run.html_url
      }
    ]);
  }

  function renderRepo(result) {
    if (result.status !== "fulfilled") {
      fillFacts(elements.repo, [{ label: "Dépôt", value: "indisponible" }]);
      return;
    }
    const repo = result.value.corps;
    fillFacts(elements.repo, [
      { label: "Nom", value: repo.full_name, link: repo.html_url },
      { label: "Branche par défaut", value: repo.default_branch },
      { label: "Étoiles", value: String(repo.stargazers_count || 0) },
      { label: "Forks", value: String(repo.forks_count || 0) },
      { label: "Issues ouvertes", value: String(repo.open_issues_count || 0) },
      { label: "Licence", value: repo.license ? repo.license.name : "non précisée" },
      { label: "Langage principal", value: repo.language || "" },
      { label: "Taille", value: formatSize(repo.size) },
      { label: "Dernière poussée", value: formatRelative(repo.pushed_at) }
    ]);
  }

  /* ------------------------------------------------------------------ */
  /* Rafraîchissement                                                    */
  /* ------------------------------------------------------------------ */

  function updateCountdown() {
    const left = Math.max(0, nextCheckAt - Date.now());
    elements.next.textContent = "dans " + formatDuration(Math.ceil(left / 1000));
  }

  function scheduleNextRefresh() {
    nextCheckAt = Date.now() + REFRESH_MS;
    updateCountdown();
    if (countdownTimer) {
      clearInterval(countdownTimer);
    }
    countdownTimer = setInterval(function () {
      if (Date.now() >= nextCheckAt) {
        clearInterval(countdownTimer);
        refresh();
        return;
      }
      updateCountdown();
    }, 1000);
  }

  async function refresh() {
    elements.refresh.disabled = true;
    elements.error.hidden = true;
    const startedAt = performance.now();

    const results = await Promise.allSettled([
      fetchLocalVersion(),
      github(""),
      github("/commits/main"),
      github("/releases/latest"),
      github("/actions/runs?branch=main&per_page=1")
    ]);
    const latency = Math.round(performance.now() - startedAt);

    const [local, repo, commit, release, run] = results;
    renderService(local, latency);
    renderRepo(repo);
    renderCommit(commit);
    renderRelease(release);
    renderCi(run);

    const githubResults = [repo, commit, release, run];
    const quotaAtteint = githubResults.some(function (result) {
      return result.status === "rejected" && result.reason && result.reason.message === "quota";
    });
    if (quotaAtteint) {
      elements.error.textContent =
        "GitHub limite les requêtes anonymes : les données du dépôt sont incomplètes, réessayez plus tard.";
      elements.error.hidden = false;
    } else if (local.status === "rejected") {
      elements.error.textContent = "Le serveur n'a pas répondu : vérifiez qu'il est démarré.";
      elements.error.hidden = false;
    }

    const remaining = repo.status === "fulfilled" ? repo.value.entetes.get("x-ratelimit-remaining") : null;
    elements.quota.textContent = remaining
      ? remaining + " requêtes restantes sur 60 par heure"
      : "quota inconnu";
    elements.last.textContent = new Date().toLocaleTimeString("fr-FR");

    elements.refresh.disabled = false;
    scheduleNextRefresh();
  }

  elements.refresh.addEventListener("click", refresh);
  refresh();
})();
