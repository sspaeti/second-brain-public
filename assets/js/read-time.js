// Reading time for GoatCounter, without cookies or storage.
//
// Canonical copy: second-brain-public/assets/js/read-time.js. The blog copies it
// with `make sync-popover` (sspaeti-hugo-blog), so edit it here.
//
// Inlined by a partial as <script data-read-endpoint="https://read.goatcounter.ssp.sh/count">.
// That endpoint is a SEPARATE GoatCounter site, so the main dashboard and totals stay clean.
// Each threshold the reader reaches on a page sends one pageview to it with the path
// "/<threshold><page path>", e.g. "/2m/brain/data-lake/". GoatCounter counts a path once per
// session (8h), so per page and day:  readers who reached 2m = visits of "/2m/<page>".
// Buckets (<10s, 10-30s, ...) are derived from those counts in the stats dashboard.
//
// Only active reading counts: the tab must be visible and the reader must have scrolled,
// moved the pointer, touched or typed within the last 90s. Cost: one 5s interval that runs
// only while the tab is visible, passive listeners that store a timestamp, 0-6 beacons per page.
// Works with the brain's SPA router (Million): a "million:navigate" restarts the timer.
;(function () {
  var script = document.currentScript
  var endpoint = script && script.dataset.readEndpoint
  if (!endpoint || !navigator.sendBeacon) return
  // Same filters as GoatCounter's count.js: no local or file pages, no headless browsers.
  if (location.protocol === "file:") return
  if (/(localhost$|^127\.|^10\.|^172\.(1[6-9]|2[0-9]|3[0-1])\.|^192\.168\.|^0\.0\.0\.0$)/.test(location.hostname)) return
  if (navigator.webdriver || window.callPhantom || window._phantom || window.__nightmare) return

  var STEPS = [[10, "10s"], [30, "30s"], [60, "1m"], [120, "2m"], [300, "5m"], [600, "10m"]]
  var TICK = 5 // seconds
  var IDLE = 90000 // ms without interaction after which time stops counting

  var here, path, seconds, next, lastActive, timer

  // The page path the main GoatCounter site records (count.js prefers the canonical link).
  var pagePath = function () {
    var loc = location
    var c = document.querySelector('link[rel="canonical"][href]')
    if (c) {
      var a = document.createElement("a")
      a.href = c.href
      if (a.hostname.replace(/^www\./, "") === location.hostname.replace(/^www\./, "")) loc = a
    }
    return loc.pathname || "/"
  }

  var send = function (label) {
    navigator.sendBeacon(
      endpoint +
        "?p=" + encodeURIComponent("/" + label + path) +
        "&t=" + encodeURIComponent(document.title) +
        "&s=" + window.screen.width +
        "&rnd=" + Math.random().toString(36).slice(2),
    )
  }

  var stop = function () {
    clearInterval(timer)
    timer = 0
  }

  var tick = function () {
    if (document.visibilityState !== "visible" || Date.now() - lastActive > IDLE) return
    seconds += TICK
    while (next < STEPS.length && seconds >= STEPS[next][0]) send(STEPS[next++][1])
    if (next >= STEPS.length) stop()
  }

  var start = function () {
    if (!timer && next < STEPS.length && document.visibilityState === "visible") timer = setInterval(tick, TICK * 1000)
  }

  var reset = function (p) {
    stop()
    here = location.pathname
    path = p
    seconds = 0
    next = 0
    lastActive = Date.now()
    start()
  }

  var active = function () {
    lastActive = Date.now()
  }

  ;["scroll", "wheel", "keydown", "pointerdown", "pointermove", "touchstart"].forEach(function (e) {
    window.addEventListener(e, active, { passive: true, capture: true })
  })
  document.addEventListener("visibilitychange", function () {
    if (document.visibilityState === "visible") {
      active()
      start()
    } else stop()
  })
  // Brain SPA navigation: a new page, a new timer (hash-only changes keep the current one).
  window.addEventListener("million:navigate", function () {
    if (location.pathname !== here) reset(location.pathname)
  })

  reset(pagePath())
})()
