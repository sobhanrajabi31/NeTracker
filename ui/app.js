"use strict";

const { invoke } = window.__TAURI__.core;

const $ = id => document.getElementById(id);

let config = {
    theme: "system",
    refresh_ms: 1000,
    speed_unit: "bytes",
    start_with_system: false,
    close_to_tray: false,
    start_minimized: false
};

let latest = null;
let timer = null;
let loading = false;

let sortKey = "total";
let ascending = false;
let hasTray = false;

const systemTheme = window.matchMedia(
    "(prefers-color-scheme: dark)"
);

function applyTheme() {
    const theme = config.theme === "system"
        ? (systemTheme.matches ? "dark" : "light")
        : config.theme;

    document.documentElement.dataset.theme = theme;

    if (latest) {
        drawGraph(latest.history);
    }
}

function format(value, bits = false) {
    const units = bits
        ? ["b", "Kb", "Mb", "Gb", "Tb"]
        : ["B", "KB", "MB", "GB", "TB"];

    let index = 0;

    value = Number(value) || 0;

    while (value >= 1000 && index < units.length - 1) {
        value /= 1000;
        index++;
    }

    let decimals = index === 0
        ? 0
        : value >= 100
            ? 1
            : 2;

    return (
        Number(value.toFixed(decimals)).toLocaleString(
            "en-US",
            { maximumFractionDigits: decimals }
        )
        + " "
        + units[index]
    );
}

function speed(value) {
    if (config.speed_unit === "bits") {
        return format(value * 8, true) + "/s";
    }

    return format(value) + "/s";
}

function showError(message) {
    $("error").hidden = !message;
    $("error").textContent = message || "";
}

function drawGraph(history) {
    const canvas = $("graph");

    const rect = canvas.getBoundingClientRect();

    if (!rect.width || !rect.height) {
        return;
    }

    const scale = window.devicePixelRatio || 1;

    const width = rect.width;
    const height = rect.height;

    const targetWidth = Math.round(width * scale);
    const targetHeight = Math.round(height * scale);

    if (
        canvas.width !== targetWidth ||
        canvas.height !== targetHeight
    ) {
        canvas.width = targetWidth;
        canvas.height = targetHeight;
    }

    const ctx = canvas.getContext("2d");

    ctx.setTransform(scale, 0, 0, scale, 0, 0);
    ctx.clearRect(0, 0, width, height);

    const style = getComputedStyle(
        document.documentElement
    );

    const color = name =>
        style.getPropertyValue(name).trim();

    for (let i = 0; i <= 3; i++) {
        const y = 1 + (height - 2) * i / 3;

        ctx.beginPath();
        ctx.moveTo(0, y);
        ctx.lineTo(width, y);

        ctx.strokeStyle = color("--graph");
        ctx.lineWidth = 1;

        ctx.stroke();
    }

    const points = history.slice(-60);

    while (points.length < 60) {
        points.unshift([0, 0]);
    }

    const peak = Math.max(
        0,
        ...points.flat()
    );

    const maximum = Math.max(1024, peak) * 1.12;

    $("graphPeak").textContent =
        peak > 0 ? "Peak " + speed(peak) : "";

    for (const index of [1, 0]) {
        ctx.beginPath();

        points.forEach((point, i) => {
            const x = (i / 59) * width;

            const y =
                height - 3 -
                (point[index] / maximum) *
                (height - 8);

            if (i === 0) {
                ctx.moveTo(x, y);
            } else {
                ctx.lineTo(x, y);
            }
        });

        ctx.strokeStyle = index === 0
            ? color("--green")
            : color("--blue");

        ctx.lineJoin = "round";
        ctx.lineCap = "round";
        ctx.lineWidth = 1.8;

        ctx.stroke();
    }
}

function span(text, className = "") {
    const element = document.createElement("span");

    element.textContent = text;

    if (className) {
        element.className = className;
    }

    return element;
}

function renderRows() {
    if (!latest) {
        return;
    }

    const query = $("search")
        .value.trim().toLowerCase();

    const entries = Object.entries(latest.apps)
        .map(([name, usage]) => ({
            name,
            ...usage,
            total: usage.download + usage.upload,
            speed: usage.down_speed + usage.up_speed
        }))
        .filter(item =>
            item.name.toLowerCase().includes(query)
        );

    entries.sort((a, b) => {
        const difference = sortKey === "name"
            ? a.name.localeCompare(b.name)
            : a[sortKey] - b[sortKey];

        return ascending
            ? difference
            : -difference;
    });

    $("count").textContent = entries.length;

    const container = $("rows");

    const scrollPosition = container.scrollTop;

    const fragment = document.createDocumentFragment();

    const maximum = Math.max(
        1,
        ...entries.map(item => item.total)
    );

    for (const item of entries) {
        const row = document.createElement("div");
        row.className = "row app-row";

        const name = document.createElement("div");
        name.className = "app-name";

        const title = document.createElement("div");

        const dot = document.createElement("i");

        dot.className = item.speed > 0
            ? "activity-dot active"
            : "activity-dot";

        const text = span(
            item.name.replace(/\.exe$/i, ""),
            "app-title"
        );

        text.title = item.name;

        title.append(dot, text);

        const track = document.createElement("div");
        track.className = "usage-track";

        const bar = document.createElement("div");
        bar.className = "usage-bar";

        bar.style.width =
            (item.total / maximum * 100) + "%";

        track.append(bar);

        name.append(title, track);

        row.append(
            name,
            span(format(item.download)),
            span(format(item.upload)),
            span(
                item.speed > 0
                    ? speed(item.speed)
                    : "—",
                item.speed > 0
                    ? "green"
                    : "inactive-speed"
            ),
            span(format(item.total))
        );

        fragment.append(row);
    }

    container.replaceChildren(fragment);
    container.scrollTop = scrollPosition;

    $("empty").hidden = entries.length !== 0;

    $("empty").textContent = query
        ? "No matching applications"
        : "Waiting for network activity";
}

function render(data) {
    latest = data;

    $("total").textContent = format(
        data.download + data.upload
    );

    $("download").textContent = format(data.download);
    $("upload").textContent = format(data.upload);

    $("downSpeed").textContent = speed(data.down_speed);

    $("upSpeed").textContent = speed(data.up_speed);

    $("date").textContent =
        new Date().toLocaleDateString(
            "en-US",
            {
                month: "short",
                day: "numeric",
                year: "numeric"
            }
        );

    $("since").textContent = data.since
        ? "Monitoring since " + data.since
        : "Starting monitor...";

    $("live").classList.toggle(
        "offline",
        !data.running
    );

    $("live").querySelector("span").textContent =
        data.running ? "Live" : "Offline";

    showError(
        data.error ||
        data.storage_error ||
        ""
    );

    drawGraph(data.history);
    renderRows();
}

async function refresh() {
    if (loading || document.hidden) {
        return;
    }

    loading = true;

    try {
        const data = await invoke("get_snapshot");
        render(data);
    } catch (error) {
        showError(String(error));
    } finally {
        loading = false;
    }
}

function scheduleRefresh() {
    clearInterval(timer);

    if (!document.hidden) {
        timer = setInterval(
            refresh,
            config.refresh_ms
        );

        refresh();
    }
}

async function openSettings() {
    $("settingsError").textContent = "";

    try {
        config = await invoke("get_config");

        hasTray = await invoke("tray_available");

        $("theme").value = config.theme;

        $("startup").checked =
            config.start_with_system;

        $("closeTray").checked =
            config.close_to_tray;

        $("minimized").checked =
            config.start_minimized;

        $("refresh").value =
            String(config.refresh_ms);

        $("units").value = config.speed_unit;

        $("closeTray").disabled = !hasTray;
        $("minimized").disabled = !hasTray;

        if (!$("settings").open) {
            $("settings").showModal();
        }
    } catch (error) {
        showError(String(error));
    }
}

$("settingsButton").addEventListener(
    "click",
    openSettings
);

$("closeSettings").addEventListener(
    "click",
    () => $("settings").close()
);

$("settingsForm").addEventListener(
    "submit",
    async event => {
        event.preventDefault();

        const next = {
            theme: $("theme").value,

            start_with_system:
                $("startup").checked,

            start_minimized:
                hasTray && $("minimized").checked,

            close_to_tray:
                hasTray && $("closeTray").checked,

            refresh_ms:
                Number($("refresh").value),

            speed_unit:
                $("units").value
        };

        try {
            config = await invoke(
                "save_config",
                { config: next }
            );

            applyTheme();

            scheduleRefresh();

            $("settings").close();

        } catch (error) {
            $("settingsError").textContent =
                String(error);
        }
    }
);

$("themeButton").addEventListener(
    "click",
    async () => {
        const next = {
            ...config,

            theme:
                document.documentElement.dataset.theme
                    === "dark"
                    ? "light"
                    : "dark"
        };

        try {
            config = await invoke(
                "save_config",
                { config: next }
            );

            applyTheme();

        } catch (error) {
            showError(String(error));
        }
    }
);

$("reset").addEventListener(
    "click",
    async () => {
        const button = $("reset");

        if (button.dataset.confirm !== "yes") {
            button.dataset.confirm = "yes";
            button.textContent = "Confirm reset";

            setTimeout(() => {
                delete button.dataset.confirm;
                button.textContent = "Reset";
            }, 3000);

            return;
        }

        try {
            await invoke("reset_statistics");

            $("settings").close();

            await refresh();

        } catch (error) {
            $("settingsError").textContent =
                String(error);
        }

        delete button.dataset.confirm;

        button.textContent = "Reset";
    }
);

$("quit").addEventListener(
    "click",
    () => invoke("quit_app")
);

$("search").addEventListener(
    "input",
    renderRows
);

const titles = {
    name: "Application",
    download: "Download",
    upload: "Upload",
    speed: "Speed",
    total: "Total"
};

document.querySelectorAll("[data-sort]")
    .forEach(button => {
        button.addEventListener(
            "click",
            () => {
                const key = button.dataset.sort;

                ascending = key === sortKey
                    ? !ascending
                    : key === "name";

                sortKey = key;

                document.querySelectorAll("[data-sort]")
                    .forEach(other => {
                        const field = other.dataset.sort;

                        other.textContent =
                            titles[field] +
                            (field === sortKey
                                ? ascending ? " ↑" : " ↓"
                                : "");
                    });

                renderRows();
            }
        );
    });

document.addEventListener(
    "visibilitychange",
    scheduleRefresh
);

window.addEventListener(
    "resize",
    () => {
        if (latest) {
            drawGraph(latest.history);
        }
    }
);

systemTheme.addEventListener(
    "change",
    applyTheme
);

async function initialize() {
    try {
        config = await invoke("get_config");

        applyTheme();

        scheduleRefresh();

        window.__TAURI__.event.listen(
            "open-settings",
            openSettings
        ).catch(() => {});

    } catch (error) {
        showError(String(error));
    }
}

initialize();
