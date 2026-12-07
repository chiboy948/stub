/* ============================================================
   Stub — ticket verifier
   DEMO registry: illustrative ticket records held on this page
   to demonstrate the checks. Real verification reads the
   Stellar ledger live; nothing here is a real transaction.
   ============================================================ */

var TICKETS = [
  {
    id: "STB-2026-00417",
    event: "Neon Static — live",
    venue: "The Foundry, Warehouse 3 — Chicago",
    date: "Fri 19 Jun 2026 · 20:00",
    holder: "Mara Jensen",
    address: "GABCD2345EFGH2345JKLM2345NPQR2345STUV2345WXYZ2345ABC2345",
    tier: "General",
    faceValue: 45,
    asset: "XLM",
    lastPrice: 45,
    status: "valid"
  },
  {
    id: "STB-2026-00931",
    event: "Neon Static — live",
    venue: "The Foundry, Warehouse 3 — Chicago",
    date: "Fri 19 Jun 2026 · 20:00",
    holder: "Devon Okafor",
    address: "GBCDE3456FGHI3456KLMN3456PQRS3456TUVW3456XYZA3456BCD3456",
    tier: "General",
    faceValue: 45,
    asset: "XLM",
    lastPrice: 90,
    status: "above-cap"
  },
  {
    id: "STB-2026-00258",
    event: "Harbour Lights Festival",
    venue: "Riverside Park, Main Stage — Milwaukee",
    date: "Sat 11 Jul 2026 · 14:00",
    holder: "Priya Raman",
    address: "GCDEF4567GHJK4567LMNP4567QRST4567UVWX4567YZAB4567CDE4567",
    tier: "General",
    faceValue: 60,
    asset: "XLM",
    lastPrice: 60,
    status: "revoked"
  },
  {
    id: "STB-2026-01102",
    event: "Harbour Lights Festival",
    venue: "Riverside Park, Main Stage — Milwaukee",
    date: "Sat 11 Jul 2026 · 14:00",
    holder: "Theo Lindqvist",
    address: "GDEFG5672HIJK5672LMNP5672QRST5672UVWX5672YZAB5672DEF5672",
    tier: "VIP",
    faceValue: 25,
    asset: "USDC",
    lastPrice: 25,
    status: "valid"
  },
  {
    id: "STB-2026-00776",
    event: "City Derby — Northside vs Rovers",
    venue: "Union Ground — Chicago",
    date: "Sun 23 Aug 2026 · 17:30",
    holder: "Ana Petrova",
    address: "GEFGH2345IJKL2345MNOP2345QRST2345UVWX2345YZAB2345EFG2345",
    tier: "Early Bird",
    faceValue: 18,
    asset: "XLM",
    lastPrice: 18,
    status: "valid"
  }
];

/* Pure lookup + check logic — no DOM access, so it can be tested. */
function lookupTicket(rawQuery) {
  var query = (rawQuery || "").trim().toUpperCase();
  if (!query) {
    return { found: false, error: "Enter a ticket ID or a Stellar address first." };
  }

  var ticket = null;
  var i;
  for (i = 0; i < TICKETS.length; i++) {
    if (TICKETS[i].id.toUpperCase() === query) { ticket = TICKETS[i]; break; }
  }
  if (!ticket) {
    for (i = 0; i < TICKETS.length; i++) {
      if (TICKETS[i].address.toUpperCase() === query) { ticket = TICKETS[i]; break; }
    }
  }

  if (!ticket) {
    return {
      found: false,
      verdict: "not-verified",
      title: "NOT VERIFIED",
      sub: "No ticket matches this ID or address.",
      checks: [
        {
          label: "Ticket exists in the registry",
          detail: "No ticket with this ID or holder address was found. A ticket that does not exist on the ledger is not a ticket.",
          pass: false
        }
      ],
      door: "Do not admit. Treat this as a fake ticket: no matching record exists, so there is nothing to verify. Offer the guest the box office — a real ticket can be looked up by the buyer\u2019s name there."
    };
  }

  var cap = ticket.faceValue + " " + ticket.asset;
  var checks = [
    {
      label: "Ticket exists and was issued by the organiser",
      detail: ticket.id + " · " + ticket.event + " · " + ticket.tier,
      pass: true
    },
    {
      label: "Holder matches the person presenting it",
      detail: "Registered to " + ticket.holder + " (" + ticket.address.slice(0, 8) + "\u2026" + ticket.address.slice(-4) + ")",
      pass: true
    },
    {
      label: "Resale price is at or below the face-value cap",
      detail: ticket.status === "above-cap"
        ? "Last listed at " + ticket.lastPrice + " " + ticket.asset + " · cap " + cap + " — the resale is above the cap, so the transfer could not settle."
        : "Last transfer: " + ticket.lastPrice + " " + ticket.asset + " · cap " + cap,
      pass: ticket.status !== "above-cap"
    },
    {
      label: "Ticket has not been revoked",
      detail: ticket.status === "revoked"
        ? "Revoked by the organiser. A revoked ticket stops verifying the moment it is revoked."
        : "Not revoked. This ticket is still live for the event.",
      pass: ticket.status !== "revoked"
    }
  ];

  var ok = checks.every(function (c) { return c.pass; });

  var door;
  if (ticket.status === "above-cap") {
    door = "Do not admit on this ticket. It was resold above its face-value cap (" + ticket.lastPrice + " " + ticket.asset + " against a cap of " + cap + "), so the transfer never settled and " + ticket.holder + " is not the lawful holder. Direct them to Stub support for a refund from the seller.";
  } else if (ticket.status === "revoked") {
    door = "Do not admit. This ticket was revoked by the organiser and no longer verifies. Direct the guest to the box office — they can check whether a replacement was issued under their name.";
  } else {
    door = "Admit " + ticket.holder + " — " + ticket.tier + " ticket for " + ticket.event + ". Check their photo ID against the holder name above, then scan them in. The ledger agrees with the ticket in their hand.";
  }

  return {
    found: true,
    ticket: ticket,
    verdict: ok ? "verified" : "not-verified",
    title: ok ? "VERIFIED" : "NOT VERIFIED",
    sub: ok ? "This ticket is good to go." : "This ticket does not pass the checks.",
    checks: checks,
    door: door
  };
}

/* Expose for testing / debugging without touching the DOM. */
if (typeof window !== "undefined") {
  window.StubVerifier = { lookup: lookupTicket, tickets: TICKETS };
}

/* ---------- DOM wiring ---------- */
if (typeof document !== "undefined" && document.addEventListener) {
  document.addEventListener("DOMContentLoaded", function () {
    var form = document.getElementById("verifyForm");
    var input = document.getElementById("verifyInput");
    var errBox = document.getElementById("verifyErr");
    var resultEmpty = document.getElementById("resultEmpty");
    var resultBody = document.getElementById("resultBody");
    var verdictBanner = document.getElementById("verdictBanner");
    var verdictIcon = document.getElementById("verdictIcon");
    var verdictTitle = document.getElementById("verdictTitle");
    var verdictSub = document.getElementById("verdictSub");
    var ticketDetails = document.getElementById("ticketDetails");
    var checksList = document.getElementById("checksList");
    var doorText = document.getElementById("doorText");

    if (!form || !input) { return; }

    var ICON_CHECK = '<svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="10"/><path d="M8 12.5l2.5 2.5L16 9.5"/></svg>';
    var ICON_CROSS = '<svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="10"/><path d="M9 9l6 6M15 9l-6 6"/></svg>';

    function showError(message) {
      errBox.textContent = message;
      errBox.hidden = false;
    }

    function render(result) {
      errBox.hidden = true;
      resultEmpty.hidden = true;
      resultBody.hidden = false;

      var ok = result.verdict === "verified";
      verdictBanner.className = "verdict " + (ok ? "verdict-ok" : "verdict-bad");
      verdictIcon.innerHTML = ok ? ICON_CHECK : ICON_CROSS;
      verdictTitle.textContent = result.title;
      verdictSub.textContent = result.sub;

      ticketDetails.innerHTML = "";
      if (result.ticket) {
        var t = result.ticket;
        var rows = [
          ["Ticket ID", t.id, false],
          ["Event", t.event, false],
          ["Date", t.date, false],
          ["Holder", t.holder, false],
          ["Stellar address", t.address, true],
          ["Tier", t.tier, false],
          ["Face value", t.faceValue + " " + t.asset, false],
          ["Resale cap", t.faceValue + " " + t.asset, false],
          ["Status", t.status === "valid" ? "Valid" : t.status === "above-cap" ? "Resold above cap" : "Revoked", false]
        ];
        rows.forEach(function (row) {
          var wrap = document.createElement("div");
          var dt = document.createElement("dt");
          dt.textContent = row[0];
          var dd = document.createElement("dd");
          dd.textContent = row[1];
          if (row[2]) { dd.className = "mono"; }
          wrap.appendChild(dt);
          wrap.appendChild(dd);
          ticketDetails.appendChild(wrap);
        });
      }

      checksList.innerHTML = "";
      result.checks.forEach(function (c) {
        var li = document.createElement("li");
        li.className = c.pass ? "pass" : "fail";
        var mark = document.createElement("span");
        mark.className = "ck";
        mark.textContent = c.pass ? "\u2713" : "\u2717";
        mark.setAttribute("aria-hidden", "true");
        var text = document.createElement("span");
        var strong = document.createElement("strong");
        strong.textContent = c.label;
        var small = document.createElement("small");
        small.textContent = c.detail;
        text.appendChild(strong);
        text.appendChild(small);
        li.appendChild(mark);
        li.appendChild(text);
        checksList.appendChild(li);
      });

      doorText.textContent = result.door;
      document.getElementById("resultCard").scrollIntoView({ behavior: "smooth", block: "nearest" });
    }

    function runLookup(value) {
      var result = lookupTicket(value);
      if (result.error) {
        showError(result.error);
        input.focus();
        return;
      }
      render(result);
    }

    form.addEventListener("submit", function (e) {
      e.preventDefault();
      runLookup(input.value);
    });

    var chips = document.querySelectorAll(".chip[data-lookup]");
    chips.forEach(function (chip) {
      chip.addEventListener("click", function () {
        input.value = chip.getAttribute("data-lookup");
        runLookup(input.value);
      });
    });
  });
}
