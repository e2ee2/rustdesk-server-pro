// Web pages for the API service: client OIDC login page and the web console.
// Plain server-rendered HTML shells + vanilla JS calling the JSON APIs in api.rs.
//
// i18n: the console is Chinese by default with an English switch. Static
// text stays Chinese inline in the HTML (the page stays usable without JS,
// and existing page-marker checks keep passing); elements carry
// data-i18n="key" (text), data-i18n-ph="key" (placeholder),
// data-i18n-title="key" (title) or data-i18n-aria="key" (aria-label) and
// the I18N_JS dictionary swaps them at runtime. JS-rendered text goes
// through t('key'). The choice is kept in localStorage ('rdp-lang',
// 'zh' default). API error strings are NOT translated: clients depend
// on their exact text.

pub const CSS: &str = r#"
/* Theme tokens (modern-web-guidance light-dark guide): three modes
   on <html data-theme>: light / dark / system (system follows the
   OS via prefers-color-scheme). The attribute is set before first
   paint by the inline script page() puts in <head>; the console
   topbar switches it and persists the choice in localStorage.
   Token values are the UI-refresh preview design system: light
   values are the preview's own; dark surface-2 / text-2 / text-3 /
   accent-soft / accent-hover are derived in the same hue family
   (surface-2 midway between surface and border, accent-soft a deep
   blue tint of the dark surface). Legacy names are kept as aliases
   (--muted = --text-2, --inset / --hover / --thead = --surface-2,
   --badge-bg = --accent-soft) so existing rules keep working.
   --link / --accent-text are decoupled from the button --accent:
   in dark mode the accent blue as text on surface / accent-soft
   falls below WCAG AA 4.5:1, so text uses a brighter blue while
   buttons keep the accent fill. */
html[data-theme="light"]{--bg:#f3f5f7;--surface:#ffffff;--surface-2:#edf0f3;--border:#e0e5ea;--text:#131820;--text-2:#57616e;--text-3:#6b7684;--accent:#1d5fd6;--accent-hover:#174eb4;--accent-soft:#e7effd;--link:#1d5fd6;--accent-text:#1d5fd6;--muted:#57616e;--inset:#edf0f3;--hover:#edf0f3;--thead:#edf0f3;--badge-bg:#e7effd;--err:#d1242f;--ok:#1a7f37;--danger:#cf222e;--danger-hover:#a40e26;--switch-off:#cbd4de;--topbar-bg:rgba(243,245,247,.82);--shadow:0 1px 2px rgba(19,24,32,.05),0 1px 3px rgba(19,24,32,.04);--radius:14px;color-scheme:light}
html[data-theme="dark"]{--bg:#0c1015;--surface:#141a21;--surface-2:#1c242e;--border:#232c37;--text:#e9edf1;--text-2:#9aa7b4;--text-3:#8a97a5;--accent:#2f6fe0;--accent-hover:#2659b8;--accent-soft:#1d2b45;--link:#6ea8fe;--accent-text:#6ea8fe;--muted:#9aa7b4;--inset:#1c242e;--hover:#1c242e;--thead:#1c242e;--badge-bg:#1d2b45;--err:#f85149;--ok:#3fb950;--danger:#b62324;--danger-hover:#8e1b1c;--switch-off:#2a3542;--topbar-bg:rgba(12,16,21,.8);--shadow:0 1px 2px rgba(0,0,0,.35);--radius:14px;color-scheme:dark}
html[data-theme="system"]{--bg:#f3f5f7;--surface:#ffffff;--surface-2:#edf0f3;--border:#e0e5ea;--text:#131820;--text-2:#57616e;--text-3:#6b7684;--accent:#1d5fd6;--accent-hover:#174eb4;--accent-soft:#e7effd;--link:#1d5fd6;--accent-text:#1d5fd6;--muted:#57616e;--inset:#edf0f3;--hover:#edf0f3;--thead:#edf0f3;--badge-bg:#e7effd;--err:#d1242f;--ok:#1a7f37;--danger:#cf222e;--danger-hover:#a40e26;--switch-off:#cbd4de;--topbar-bg:rgba(243,245,247,.82);--shadow:0 1px 2px rgba(19,24,32,.05),0 1px 3px rgba(19,24,32,.04);--radius:14px;color-scheme:light}
@media (prefers-color-scheme: dark){html[data-theme="system"]{--bg:#0c1015;--surface:#141a21;--surface-2:#1c242e;--border:#232c37;--text:#e9edf1;--text-2:#9aa7b4;--text-3:#8a97a5;--accent:#2f6fe0;--accent-hover:#2659b8;--accent-soft:#1d2b45;--link:#6ea8fe;--accent-text:#6ea8fe;--muted:#9aa7b4;--inset:#1c242e;--hover:#1c242e;--thead:#1c242e;--badge-bg:#1d2b45;--err:#f85149;--ok:#3fb950;--danger:#b62324;--danger-hover:#8e1b1c;--switch-off:#2a3542;--topbar-bg:rgba(12,16,21,.8);--shadow:0 1px 2px rgba(0,0,0,.35);--radius:14px;color-scheme:dark}}
/* Self-hosted Manrope (variable, wght 200..800) served by hbbs at
   /fonts/manrope.woff2; no external font CDN is ever referenced. */
@font-face{font-family:"Manrope";src:url("/fonts/manrope.woff2") format("woff2");font-weight:200 800;font-display:swap}
*{box-sizing:border-box}body{margin:0;font-family:"Manrope","PingFang SC","Hiragino Sans GB","Microsoft YaHei","Noto Sans SC",sans-serif;background:var(--bg);color:var(--text);font-size:15px;line-height:1.55;font-variant-numeric:tabular-nums}
.avatar{border-radius:50%;flex-shrink:0;display:inline-flex;align-items:center;justify-content:center;overflow:hidden;vertical-align:middle}
.avatar svg{width:100%;height:100%;display:block}
.avatar img{width:100%;height:100%;object-fit:cover;display:block}
#who-av{cursor:pointer;border:0;background:transparent;padding:0}
.av-grid{display:grid;grid-template-columns:repeat(6,1fr);gap:10px;margin:12px 0}
.av-opt{cursor:pointer;border:2px solid transparent;border-radius:50%;padding:0;background:transparent}
.av-opt:hover{background:transparent}
.av-opt.sel{border-color:var(--accent)}
pre.logview{background:var(--inset);border:1px solid var(--border);border-radius:10px;padding:10px;font-size:12.8px;line-height:1.55;max-height:420px;overflow:auto;white-space:pre-wrap;word-break:break-all;margin:0}
#toast{position:fixed;top:14px;left:50%;transform:translateX(-50%);z-index:99;background:var(--surface);color:var(--text);border:1px solid var(--border);border-radius:12px;padding:8px 18px;font-size:14px;display:none;box-shadow:0 8px 24px rgba(0,0,0,.18)}
#toast.ok{color:var(--ok);border-color:var(--ok)}
#toast.err{color:var(--err);border-color:var(--err)}
#menu-btn{display:none}
.sb-overlay{display:none}
a{color:var(--link)}.wrap{max-width:1240px;margin:0 auto;padding:0 28px 26px}
.card{background:var(--surface);border:1px solid var(--border);border-radius:var(--radius);box-shadow:var(--shadow);padding:20px;margin-bottom:16px}
h1{font-size:19px;font-weight:600;margin:0 0 16px}h2{font-size:15.5px;margin:0 0 12px}
input,select{width:100%;padding:9px 10px;margin:6px 0 12px;background:var(--surface);border:1px solid var(--border);border-radius:10px;color:var(--text);font-size:14px}
input:not([type="checkbox"]):focus,select:focus{border-color:var(--accent);box-shadow:0 0 0 3px var(--accent-soft);outline:none}
label{font-size:13px}
label:has(>input[type="checkbox"]){font-size:14.5px}
button{background:var(--accent);color:#fff;border:0;border-radius:10px;padding:9px 16px;cursor:pointer;font-size:14px;line-height:20px;white-space:nowrap;flex-shrink:0}
button:hover{background:var(--accent-hover)}button.danger{background:var(--danger)}button.danger:hover{background:var(--danger-hover)}button.ghost{background:var(--surface);border:1px solid var(--border);color:var(--text)}
button.ghost:hover{background:var(--surface-2)}
button:focus-visible{outline:2px solid var(--accent);outline-offset:2px}
table{width:100%;border-collapse:separate;border-spacing:0;font-size:14px}td,th{padding:8px;border-bottom:1px solid var(--border);border-right:1px solid var(--border);text-align:center;vertical-align:middle}td:last-child,th:last-child{border-right:0}th{font-size:12px;font-weight:500}
tbody tr:nth-child(even) td,tbody tr:nth-child(even) th{background:var(--surface-2)}
tbody tr:hover td,tbody tr:hover th{background:var(--accent-soft)}
/* text-align centers inline cell content (text, .pill, .os-chip,
   .badge, .avatar + name, button groups); the one block-level flex
   structure inside a cell — the generated-client download link row
   (.dl) — centers as a group instead, with its input no longer
   stretching to fill the cell. Scoped to .table-wrapper so .dl rows
   outside tables (config card, link banners) keep full-width inputs. */
.table-wrapper td .dl{justify-content:center}
.table-wrapper td .dl input{flex:0 1 220px}
.err{color:var(--err);min-height:20px}.ok{color:var(--ok)}.muted{color:var(--muted);font-size:12.5px}
/* Font-size role alignment with the UI preview type scale: generic
   auxiliary text is .muted (12.5px); the roles below keep their own
   preview sizes instead of inheriting the generic one. */
.row .card>.muted{font-size:13px}
#who{font-size:14px}
#log-list td,#tok-list td{font-size:14px}
#locks-card h2{font-size:14.5px}
#av-dialog h2{font-size:17px}
#cfg-body>p.muted:last-child{font-size:13px}
.center{max-width:380px;margin:12vh auto}
.row{display:flex;gap:16px;flex-wrap:wrap}.row .card{flex:1;min-width:240px}
.stat{font-size:27px;font-weight:600;letter-spacing:-0.01em}
.stat-card{cursor:pointer}
.stat-card:focus-visible{outline:2px solid var(--accent);outline-offset:2px}
nav{display:flex;gap:8px;flex-wrap:wrap;margin-bottom:16px}
nav button{background:var(--surface-2);border:1px solid var(--border)}nav button.active{background:var(--accent-soft);border-color:transparent;color:var(--accent-text)}
section{display:none}section.active{display:block}
.dl{display:flex;gap:8px;align-items:center}.dl input{margin:0;min-width:0;flex:1}
table.gent{table-layout:fixed}
td.fname{word-break:break-all;font-size:12.5px;line-height:1.5}
td.nowrap{white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
/* v43: responsive tables (modern-web-guidance responsive-table +
   single-line-overflow guides). Every console table sits in a
   .table-wrapper: a scroll container, keyboard-focusable via
   tabindex=0, that is also the container-query scope. Headers stick
   while scrolling; under 600px the table becomes stacked cards with
   labels injected from --label-N variables (set per table in JS).
   Long cells truncate with an ellipsis; the full text stays in the
   DOM, shows via the title attribute on hover, and on narrow (touch)
   screens the stacked layout shows it in full — the wrapper's
   horizontal scroll is the other route to content that does not fit.
   v44: a truncated cell also expands in place on click/tap (or
   Enter/Space when focused), wrapping within its fixed column. */
.table-wrapper{overflow:auto;max-inline-size:100%;max-block-size:min(500px,80vh);container-type:inline-size}
.table-wrapper table{table-layout:fixed}
thead{position:sticky;inset-block-start:0;z-index:1}
thead th{position:sticky;inset-block-start:0;background:var(--thead)}
tbody th{position:sticky;inset-inline-start:0;background:var(--surface)}
td.trunc{white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
/* v44: click/tap a truncated cell to expand it in place. The table
   layout is fixed, so the column width does not move; the text only
   wraps within its own column and the row grows taller. */
td.trunc.expanded{white-space:normal;overflow:visible;text-overflow:clip;overflow-wrap:anywhere}
td.trunc.expanded .os-chip{white-space:normal;overflow-wrap:anywhere}
td.trunc[tabindex]{cursor:pointer}
td.trunc:focus-visible{outline:2px solid var(--accent);outline-offset:-2px}
.table-wrapper table.kv td{overflow-wrap:anywhere}
@container (width < 600px){
.table-wrapper table{min-width:0!important}
.table-wrapper table,.table-wrapper thead,.table-wrapper tbody,.table-wrapper tr,.table-wrapper th,.table-wrapper td{display:block}
.table-wrapper thead{display:none}
.table-wrapper td::before{font-size:12px}
.table-wrapper tr{margin-block-end:1.5rem;border:1px solid var(--border)}
.table-wrapper tbody th{position:sticky;inset-block-start:0;z-index:2;background:var(--thead)}
.table-wrapper td.trunc,.table-wrapper td.nowrap{white-space:normal;overflow:visible;text-overflow:clip}
.table-wrapper td,.table-wrapper th{border-right:0;text-align:left}
.table-wrapper td .dl{justify-content:flex-start}
.table-wrapper td .dl input{flex:1}
.table-wrapper tbody tr:nth-child(even) td,.table-wrapper tbody tr:hover td{background:transparent}
.table-wrapper tbody tr.srch-hit td{background:var(--accent-soft)}
.table-wrapper td.trunc .os-chip{white-space:normal;overflow-wrap:anywhere}
.table-wrapper td:nth-child(1)::before{content:var(--label-1) ": ";font-weight:500;color:var(--muted)}
.table-wrapper td:nth-child(2)::before{content:var(--label-2) ": ";font-weight:500;color:var(--muted)}
.table-wrapper td:nth-child(3)::before{content:var(--label-3) ": ";font-weight:500;color:var(--muted)}
.table-wrapper td:nth-child(4)::before{content:var(--label-4) ": ";font-weight:500;color:var(--muted)}
.table-wrapper td:nth-child(5)::before{content:var(--label-5) ": ";font-weight:500;color:var(--muted)}
.table-wrapper td:nth-child(6)::before{content:var(--label-6) ": ";font-weight:500;color:var(--muted)}
.table-wrapper td:nth-child(7)::before{content:var(--label-7) ": ";font-weight:500;color:var(--muted)}
.table-wrapper td:nth-child(8)::before{content:var(--label-8) ": ";font-weight:500;color:var(--muted)}
#dev-list td:nth-child(4),#dev-list td:nth-child(5),#dev-list td:nth-child(6),#dev-list td:nth-child(8){display:none}
#dev-list .table-wrapper.show-all td:nth-child(4),#dev-list .table-wrapper.show-all td:nth-child(5),#dev-list .table-wrapper.show-all td:nth-child(6),#dev-list .table-wrapper.show-all td:nth-child(8){display:block}
}
code{background:var(--inset);padding:2px 6px;border-radius:6px;font-size:13px}
.cap{display:flex;gap:8px;align-items:center}.cap img{height:54px;border:1px solid var(--border);border-radius:10px;background:var(--surface-2);display:block}.cap input{margin:0}
.capbtn{background:transparent;border:0;padding:0;cursor:pointer}.capbtn:hover{background:transparent}
.capq{font-size:18px;font-weight:500;white-space:nowrap}
.linkbtn{background:none;border:0;color:var(--link);padding:0;font-size:13.5px;cursor:pointer;text-decoration:underline}.linkbtn:hover{background:none}
.changelog{white-space:pre-wrap;word-break:break-word;max-height:280px;overflow-y:auto;background:var(--inset);border:1px solid var(--border);border-radius:10px;padding:10px;font-size:13px;line-height:1.6}
.langrow{display:flex;gap:6px;justify-content:flex-end;margin-bottom:12px}
button.langbtn.active{background:var(--accent);border-color:var(--accent);color:#fff}
.badge{display:inline-block;background:var(--badge-bg);color:var(--accent-text);border-radius:999px;padding:1px 8px;font-size:11.5px;margin-left:6px;white-space:nowrap}
footer{border-top:1px solid var(--border);margin-top:8px;padding:16px 0 8px}
footer h2{font-size:14px}
/* v46: sidebar layout (modern-web-guidance navigation-drawer guide,
   sidebar variant: the same element is a persistent sidebar on wide
   screens and an icon rail on narrower ones; responsive-design guide:
   dynamic viewport units for the full-height sidebar). */
.layout{display:flex;min-height:100vh}
.sidebar{width:250px;flex-shrink:0;position:sticky;top:0;height:100vh;height:100dvh;display:flex;flex-direction:column;background:var(--surface);border-inline-end:1px solid var(--border)}
.sb-brand{display:flex;align-items:center;gap:10px;padding:16px 16px 12px}
.sb-logo{flex-shrink:0;width:28px;height:28px;border-radius:6px;display:block}
.topbar-logo{flex-shrink:0;width:24px;height:24px;border-radius:5px;display:block}
.auth-brand{display:flex;align-items:center;gap:10px}
.auth-logo{flex-shrink:0;width:30px;height:30px;border-radius:6px;display:block}
.sb-brand h1{font-size:16px;margin:0;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.sidebar nav{flex:1;overflow-y:auto;display:flex;flex-direction:column;gap:2px;padding:4px 8px;margin:0}
.nav-group-label{padding:10px 10px 4px;font-size:11.5px;color:var(--text-3);white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.sidebar nav button{display:flex;align-items:center;gap:10px;width:100%;text-align:left;background:transparent;border:1px solid transparent;border-radius:10px;padding:9px 10px;color:var(--text);font-size:14.5px;font-weight:500}
.sidebar nav button:hover{background:var(--hover)}
.sidebar nav button.active{background:var(--accent-soft);border-color:transparent;color:var(--accent-text)}
.sidebar nav button.active:hover{background:var(--accent-soft)}
.nav-ic{flex-shrink:0;width:16px;height:16px}
.nav-ic svg{width:16px;height:16px;display:block}
.nav-label{white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.sb-collapse{margin:8px;border:1px solid var(--border);background:var(--surface-2);border-radius:10px;padding:8px;cursor:pointer;color:var(--text)}
.sb-collapse:hover{background:var(--accent-soft)}
.sidebar.collapsed{width:60px}
.sidebar.collapsed .sb-brand h1,.sidebar.collapsed .nav-label,.sidebar.collapsed .nav-group-label{display:none}
.sidebar.collapsed .sb-brand{justify-content:center;padding:16px 0 12px}
.sidebar.collapsed nav button{justify-content:center;padding:9px 0}
.main{flex:1;min-width:0}
/* Preview-style topbar: full-bleed sticky bar over the page
   background, translucent with a backdrop blur (not a solid strip). */
.topbar{display:flex;align-items:center;gap:8px;flex-wrap:wrap;position:sticky;top:0;z-index:30;background:var(--topbar-bg);backdrop-filter:blur(10px);-webkit-backdrop-filter:blur(10px);border-bottom:1px solid var(--border);margin:0 -28px 20px;padding:14px 28px}
.topbar-title{font-size:19px;font-weight:600;margin-inline-end:auto;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
/* No bold anywhere: weights cap at 600 (headings/stats), with
   emphasis elements included so JS-rendered markup follows too. */
b,strong{font-weight:600}
/* Topbar icon buttons (theme cycle, language toggle): the current
   state is carried by the icon + title/aria-label, not text. */
.iconbtn{display:inline-flex;align-items:center;justify-content:center;width:38px;height:38px;padding:0}
.iconbtn svg{width:18px;height:18px;display:block}
/* Topbar user menu: the avatar + username chip opens a dropdown
   holding the avatar / change-password / logout entries. */
.user-menu-wrap{position:relative}
.user-chip{display:inline-flex;align-items:center;gap:8px;background:transparent;border:1px solid transparent;border-radius:10px;padding:4px 8px 4px 4px;color:var(--text)}
.user-chip:hover{background:var(--surface-2)}
.user-chip .caret{flex-shrink:0;color:var(--text-3)}
.user-menu{position:absolute;inset-inline-end:0;top:calc(100% + 6px);min-width:160px;background:var(--surface);border:1px solid var(--border);border-radius:12px;box-shadow:0 10px 30px rgba(0,0,0,.16);padding:6px;z-index:50}
.user-menu button{display:flex;align-items:center;gap:9px;width:100%;text-align:left;background:transparent;border:0;border-radius:8px;padding:8px 10px;color:var(--text);font-size:14px}
.user-menu button:hover{background:var(--surface-2)}
.user-menu button svg{width:16px;height:16px;flex-shrink:0}
.user-menu button.danger{color:var(--danger)}
.user-menu{min-width:212px}
.um-head{display:flex;align-items:center;gap:10px;padding:8px 10px 10px;border-bottom:1px solid var(--border);margin-bottom:6px}
.um-name{font-size:14px;font-weight:500;line-height:1.35;white-space:nowrap}
.um-sub{font-size:12px;color:var(--text-3);line-height:1.35;white-space:nowrap}
/* Topbar search: input with a results dropdown (devices + users). */
.search-wrap{position:relative}
.search-wrap input{width:230px;margin:0;padding-inline-start:32px;background:var(--surface)}
.search-ic{position:absolute;inset-inline-start:9px;top:50%;transform:translateY(-50%);color:var(--text-3);display:inline-flex;pointer-events:none}
.search-ic svg{width:15px;height:15px;display:block}
.search-results{position:absolute;inset-inline-end:0;top:calc(100% + 6px);width:320px;max-width:86vw;max-height:60vh;overflow:auto;background:var(--surface);border:1px solid var(--border);border-radius:12px;box-shadow:0 10px 30px rgba(0,0,0,.16);padding:6px;z-index:50}
.srch-group{padding:7px 10px 3px;font-size:11.5px;color:var(--text-3)}
.srch-item{display:block;width:100%;text-align:left;background:transparent;border:0;border-radius:8px;padding:7px 10px;color:var(--text);font-size:14px;cursor:pointer}
.srch-item:hover{background:var(--surface-2)}
.srch-item.active{background:var(--surface-2)}
.srch-item .sub{display:block;font-size:12px;color:var(--text-3);white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.srch-empty{padding:9px 10px;font-size:13px;color:var(--text-3)}
tbody tr.srch-hit td{background:var(--accent-soft)}
/* Overview stat cards: soft tinted icon block (preview language). */
.stat-ic{width:40px;height:40px;border-radius:12px;display:flex;align-items:center;justify-content:center;margin-bottom:10px}
.stat-ic svg{width:20px;height:20px;display:block}
.ic-blue{background:rgba(59,130,246,.13);color:#2f7cf6}
.ic-green{background:rgba(34,197,94,.14);color:#16a34a}
.ic-orange{background:rgba(245,158,11,.16);color:#d97706}
/* Under 1024px the sidebar is an icon rail by CSS (same look as
   .collapsed, so the two rule sets must stay in sync) and the
   collapse toggle is hidden; the rail keeps every nav entry one
   tap away on phones instead of hiding it behind a hamburger. */
@media (max-width:1023px){
.sidebar{width:60px}
.sidebar .sb-brand h1,.sidebar .nav-label,.sidebar .nav-group-label{display:none}
.sidebar .sb-brand{justify-content:center;padding:16px 0 12px}
.sidebar nav button{justify-content:center;padding:9px 0}
.sb-collapse{display:none}
}
@media (max-width:599px){
#who{display:none}
.search-wrap{order:10;flex-basis:100%}
.search-wrap input{width:100%}
button#dev-details-toggle{display:inline-block}
/* Phone: the sidebar becomes a drawer (navigation-drawer guide):
   off-canvas until the topbar menu button opens it, with a scrim. */
.sidebar{position:fixed;inset-inline-start:0;top:0;z-index:40;width:250px;transform:translateX(-105%);transition:transform .2s ease}
.sidebar .sb-brand h1,.sidebar .nav-label,.sidebar .nav-group-label{display:block}
.sidebar .sb-brand{justify-content:flex-start;padding:16px 16px 12px}
.sidebar nav button{justify-content:flex-start;padding:9px 10px}
.sidebar.open{transform:none;box-shadow:0 0 40px rgba(0,0,0,.45)}
.sb-overlay{display:none;position:fixed;inset:0;background:rgba(0,0,0,.45);z-index:39}
.sb-overlay.show{display:block}
#menu-btn{display:inline-flex}
}
@media (max-width:640px){
.stat{font-size:23px}
.wrap{padding:0 14px 18px}
.topbar{margin:0 -14px 16px;padding:12px 14px}
.set-savebar{top:116px}
}
/* Plain checkboxes, not switches: a switch implies instant apply,
   but settings save in bulk, so the native box is the honest shape. */
input[type="checkbox"]{width:16px;height:16px;accent-color:var(--accent);padding:0;margin:0;cursor:pointer;flex-shrink:0;vertical-align:middle}
input[type="checkbox"]:focus-visible{outline:2px solid var(--accent);outline-offset:2px}
input[type="checkbox"]:disabled{opacity:.5;cursor:default}
.set-savebar{position:sticky;top:66px;z-index:5;display:flex;align-items:center;gap:10px;justify-content:space-between;background:var(--surface);border:1px solid var(--border);border-radius:10px;padding:8px 12px;margin-bottom:14px}
#set-dirty{font-size:13px;color:var(--text-2);visibility:hidden}
.set-savebar.dirty #set-dirty{visibility:visible}
#dev-details-toggle{display:none}
.dev-stale{color:#b45309;font-size:13px}
html[data-theme="dark"] .dev-stale{color:#fbbf24}
/* Device status pill + OS chip (preview table language). */
.pill{display:inline-flex;align-items:center;padding:2px 10px;border-radius:999px;font-size:12.5px;line-height:1.5;white-space:nowrap}
.pill.on{background:color-mix(in srgb,var(--ok) 13%,transparent);color:var(--ok)}
.pill.off{background:var(--surface-2);color:var(--text-2)}
.os-chip{display:inline-block;background:var(--surface-2);color:var(--text-2);border-radius:6px;padding:1px 8px;font-size:12.5px;white-space:nowrap;vertical-align:middle}
.aud-tab.active{background:var(--accent-soft);color:var(--accent-text);border-color:transparent}
dialog::backdrop{background:rgba(10,14,20,.45)}
"#;

// Shared i18n dictionary + helpers, injected into every page by page().
// Placeholders {n} / {v} are replaced by the caller with .replace().
// NOTE: never introduce a double-quote immediately followed by a hash
// in here: it would terminate the Rust raw string. JS strings use
// single quotes and contain no ASCII apostrophes.
const I18N_JS: &str = r#"<script>
const I18N={zh:{
'app.title':'RustDesk 服务控制台','app.logout':'退出登录','app.loading':'加载中…',
'search.ph':'搜索设备 / 用户 / IP','search.devices':'设备','search.users':'用户','search.empty':'无结果',
'app.load_failed':'加载失败','app.colon':'：','app.period':'。','app.retry':'重试',
'app.po':'（','app.pc':'）',
'app.unknown_err':'未知错误','app.network_err':'网络错误，请重试','app.op_failed':'操作失败',
'app.failed':'失败','app.copy':'复制','app.copied':'已复制','app.copy_failed':'复制失败',
'app.download':'下载','app.delete':'删除','app.cancel':'取消','app.close':'关闭','app.confirm':'请确认',
'app.load_fail_refresh':'加载失败，请检查网络后刷新页面','app.who_admin':'（管理员）',
'auth.username':'用户名','auth.password':'密码','auth.password_min':'密码（至少 6 位）',
'auth.captcha':'验证码','auth.cap_img_ph':'输入图片中的字符','auth.cap_text_ph':'输入计算结果',
'auth.cap_refresh':'点击刷新验证码','auth.cap_aria':'刷新验证码','auth.cap_alt':'图片验证码','auth.cap_loading':'加载中…',
'auth.cap_load_fail':'加载失败，请重试','auth.cap_to_text':'看不清？改用文字题',
'auth.cap_to_img':'改用图片验证码','auth.signin':'登录','auth.signup':'注册',
'auth.signin_fail':'登录失败','auth.signup_fail':'注册失败','auth.signup_title':'注册账号',
'auth.no_account':'没有账号？','auth.first_admin':'（首个注册用户自动成为管理员）',
'auth.has_account':'已有账号？','auth.network_err':'网络错误，请检查连接后重试',
'auth.login_page_title':'登录 - RustDesk 服务控制台','auth.register_page_title':'注册 - RustDesk 服务控制台',
'auth.oidc_title':'登录 RustDesk','auth.oidc_desc':'使用你的账号登录，登录后请返回 RustDesk 客户端。','auth.oidc_device':'设备',
'auth.oidc_ok_title':'登录成功','auth.oidc_ok_desc':'请返回 RustDesk 客户端，登录状态会自动完成。可以关闭此页面。',
'pwd.title':'修改密码','pwd.old':'旧密码','pwd.new':'新密码','pwd.confirm':'确认新密码',
'pwd.old_ph':'当前使用的密码','pwd.new_ph':'新密码（至少 6 位）','pwd.confirm_ph':'再次输入新密码',
'pwd.submit':'确认修改','pwd.ok':'密码已修改。其他设备上的登录已失效，请用新密码重新登录。',
'pwd.mismatch':'两次输入的新密码不一致','pwd.empty_old':'请输入旧密码','pwd.short':'新密码至少 6 位',
'mfa.title':'多因素认证','mfa.on':'已开启','mfa.off':'未开启','mfa.enable':'开启','mfa.disable':'关闭',
'mfa.scan':'用验证器 App 扫码，或手动输入密钥','mfa.secret':'密钥','mfa.code':'验证码','mfa.code_ph':'6 位验证码或恢复码',
'mfa.verify_enable':'验证并开启','mfa.recovery':'恢复码','mfa.recovery_warn':'恢复码只显示一次，请妥善保存。每个恢复码只能用一次。',
'mfa.download':'下载恢复码','mfa.regen':'重新生成恢复码','mfa.left':'剩余恢复码','mfa.required':'管理员已强制开启 MFA，请先绑定验证器。',
'mfa.set_required':'强制开启 MFA（所有用户须绑定验证器）','mfa.reset':'重置 MFA','mfa.reset_confirm':'重置 {n} 的 MFA？该用户需重新绑定。',
'link.title':'链路诊断','link.relays':'中继节点 {o}/{t} 在线','link.no_relay':'未注册中继节点，连接走本机中继或直连。',
'link.hbbr_down':'{n} 个在线节点的中继进程未运行，检查节点状态。','link.rotation':'轮询列表 {n} 条',
'link.rotation_empty':'轮询列表为空，中继分配走默认地址。','link.devices':'设备 {o}/{t} 在线',
'link.relayed':'{n} 台设备最近经中继连接，其余为直连或未连接。','link.all_relayed':'多数设备经中继连接，检查打洞与端口转发可降低延迟。',
'relay.ai_prompt':'复制 AI 部署提示词','relay.ai_text':'帮我在这台机器上部署 RustDesk 中继节点：1) 下载并解压中继节点包（含 relay-agent 与 hbbr）；2) 在解压目录执行：{cmd}；3) 确认防火墙放行 TCP 21117 与 21119；4) 注册成功后告诉我节点名称，我在控制台把它加入轮询。注册链接只能用一次，不要转发。',
'log.act.mfa_enable':'开启 MFA','log.act.mfa_disable':'关闭 MFA','log.act.mfa_recovery':'重新生成恢复码','log.act.mfa_reset':'重置 MFA',
'nav.overview':'概览','nav.devices':'设备','nav.audit':'审计日志','nav.users':'用户管理','nav.tokens':'API key',
'nav.genclient':'生成客户端','nav.settings':'服务器设置',
'nav.g_devices':'设备与审计','nav.g_manage':'管理与工具','nav.collapse':'收起侧边栏',
'nav.expand':'展开侧边栏','nav.label':'主导航',
'nav.relays':'中继节点','nav.logs':'日志管理',
'theme.light':'浅色','theme.dark':'深色','theme.system':'跟随系统',
'av.title':'修改头像','av.upload':'上传图片','av.bad_image':'图片读取失败',
'log.op_title':'操作日志','log.presence_title':'设备日志','log.presence_ph':'设备 ID / 用户名','log.event':'事件','log.user_ph':'账号','log.all_actions':'全部动作','log.clear':'清空','log.clear_confirm':'清空全部操作日志？删除不可恢复。','log.empty':'暂无记录','log.time':'时间','log.ip':'来源 IP','log.action':'动作','log.detail':'详情','log.srv_title':'服务端日志','log.srv_pick':'选择要查看的日志文件',
'log.act.login_ok':'登录成功','log.act.login_fail':'登录失败','log.act.logout':'退出','log.act.change_password':'修改密码','log.act.reset_password':'重置密码','log.act.create_user':'新建用户','log.act.delete_user':'删除用户','log.act.settings_save':'修改设置','log.act.gen_client':'生成客户端','log.act.delete_gen_client':'删除生成记录','log.act.delete_token':'删除 API key','log.act.delete_relay':'删除中继节点','log.act.unlock':'解除锁定','log.act.oplog_clear':'清空操作日志','log.act.device_bind':'绑定设备','log.act.device_unbind':'解绑设备',
'lock.title':'被锁定 IP 与账号','lock.empty':'当前没有被锁定的 IP 或账号','lock.kind':'类型','lock.kind_ip':'IP','lock.kind_account':'账号','lock.key':'IP / 账号','lock.until':'到期时间','lock.level':'锁定级别','lock.unlock':'解除锁定','lock.admin_only':'权限不足！',
'lset.title':'登录锁定','lset.strategy':'锁定策略','lset.ip_first':'优先锁 IP（公网来源计 IP，内网来源计账号）','lset.both':'IP 与账号都计','lset.ip_en':'启用 IP 锁定','lset.ip_max':'IP 失败次数上限','lset.ip_secs':'IP 锁定时长（秒）','lset.acct_en':'启用账号锁定','lset.acct_max':'账号失败次数上限','lset.acct_secs':'账号锁定基础时长（秒，连续触发翻倍）','lset.window':'失败计数窗口（秒）','lset.retention':'操作日志保留天数（0 = 不自动清理）',
'ov.users':'注册用户','ov.devices':'已绑定设备','ov.dev_online':'在线 {o} / 全部 {t}','ov.peers':'已注册终端（hbbs）',
'ov.about':'说明','ov.about_text':'客户端在「设置 → 网络」填入本服务器地址，或直接使用「生成客户端」里预绑定配置的安装包，即可配合账号登录使用。设备在客户端登录账号后会通过心跳自动绑定到所属用户。',
'ov.load_fail':'概览加载失败，请刷新重试','ov.load_fail2':'概览加载失败：',
'dev.title':'设备','dev.refresh':'刷新','dev.updated':'更新于 ',
'dev.empty':'暂无设备。','dev.id':'设备 ID',
'dev.status':'状态','dev.hostname':'主机名','dev.os':'系统','dev.owner':'所属用户',
'dev.version':'版本','dev.last_seen':'最近在线','dev.last_relay':'最近使用的中继','dev.online':'● 在线','dev.offline':'● 离线',
'dev.unbound':'未绑定','dev.manual':'手动','dev.owner_edit':'修改','dev.owner_title':'修改所属用户','dev.save':'保存','dev.filter_all':'全部','dev.filter_online':'在线','dev.filter_offline':'离线','dev.filter_unbound':'未绑定','dev.stale':'数据可能过期','dev.show_details':'详情','dev.hide_details':'收起',
'usr.title':'用户管理','usr.username':'用户名','usr.role':'角色','usr.status':'状态',
'usr.created':'注册时间','usr.actions':'操作','usr.admin':'管理员','usr.regular':'普通',
'usr.disabled':'已禁用','usr.active':'正常','usr.enable':'启用','usr.disable':'禁用',
'usr.unadmin':'取消管理员','usr.make_admin':'设管理员','usr.reset_pwd':'重置密码','usr.disable_confirm':'禁用 {n}？该账号将无法登录。','usr.admin_confirm':'设 {n} 为管理员？管理员可管理全部设置与用户。','usr.unadmin_confirm':'取消 {n} 的管理员权限？',
'usr.delete_confirm':'删除用户 {n}？该账号将无法登录，其设备变为未绑定，名下 API key 同时吊销；删除不可恢复。',
'usr.pwd_prompt':'为 {n} 设置新密码（至少 6 位）','usr.pwd_reset':'已重置',
'usr.create':'新建用户','usr.create_submit':'创建','usr.password':'密码','usr.new_name_ph':'用户名（3-32 位字母、数字、_-.)','usr.new_pass_ph':'密码（至少 6 位）','usr.created_ok':'用户已创建',
'tok.title':'API key（供第三方系统集成）','tok.desc1':'请求带',
'tok.desc2':'即可调用管理接口。API key 只在创建时显示一次。','tok.remark':'备注',
'tok.remark_ph':'如：内部系统','tok.create':'添加 API key','tok.created':'创建时间',
'tok.last_used':'最近使用','tok.revoke':'吊销','tok.empty':'暂无 API key',
'tok.new_label':'新 API key（只显示一次，请保存）：',
'tok.revoke_confirm':'吊销 API key「{n}」？使用该 key 的程序将立即无法访问，吊销不可恢复。',
'tok.revoke_failed':'吊销失败','tok.save_remark':'保存备注',
'gen.title':'生成预绑定客户端',
'gen.desc':'生成的安装包已内置本服务器地址与密钥（编码进文件名，界面不显示服务器与密钥设置）。把下载链接发给用户即可，用户安装后直接登录账号使用。',
'gen.label':'备注（可选）','gen.label_ph':'如：公司办公电脑','gen.btn':'生成 Windows 客户端',
'gen.file':'文件','gen.remark':'备注','gen.by':'生成者','gen.time':'生成时间',
'gen.link':'下载链接',
'gen.empty_admin':'尚未生成。先在「服务器设置」里填公网地址并下载模板。',
'gen.empty_user':'尚未生成。生成前需管理员先在服务器设置里填公网地址并下载模板。',
'gen.failed':'生成失败',
'gen.delete_confirm':'删除生成的客户端「{n}」？删除后，已发出的下载链接立即失效，且不可恢复。',
'gen.delete_failed':'删除失败',
'cfg.title':'官方客户端手动配置',
'cfg.desc':'已经装好官方 RustDesk 客户端的用户不用下载上面的安装包：在官方客户端「设置 → 网络」里填入下面四项，保存后即可登录本服务器的账号使用。下面显示的值与生成客户端内置的配置完全一致。',
'cfg.unconfigured_admin':'尚未在「服务器设置」里填写公网地址，填好后这里会显示客户端配置。',
'cfg.unconfigured_user':'管理员尚未填写服务器公网地址，暂时无法显示客户端配置。',
'cfg.host':'ID 服务器','cfg.relay':'中继服务器','cfg.api':'API 服务器','cfg.key':'密钥（Key）',
'cfg.copy_all':'一键复制配置',
'cfg.copy_hint':'复制后，在官方客户端「设置 → 网络」点粘贴图标即可导入整份配置，无需逐项填写。',
'cfg.qr_hint':'安卓客户端在服务器设置页点扫码图标，扫此码即可导入配置。',
'dl.title':'其他平台下载',
'dl.desc':'其他平台请下载官方 RustDesk 客户端，安装后按上方「官方客户端手动配置」填写服务器地址与密钥，即可登录本服务器的账号使用。默认显示官方直链；勾选「镜像加速」后切换为经 GitHub 镜像下载的加速链接（iOS 为 App Store 直链，不受影响）。',
'dl.mirror':'镜像加速','dl.empty':'暂无可下载的版本。','dl.latest':'官方最新版本：',
'dl.platform':'平台','dl.file':'文件','dl.download':'下载','dl.official':'官方下载',
'dl.mirror_link':'加速下载','dl.appstore':'App Store',
'set.title':'服务器设置','set.host_label':'服务器公网地址（域名或 IP，不要带端口，生成客户端必填）',
'set.host_ph':'如 rd.example.com 或 203.0.113.10',
'set.api_label':'API 地址覆盖（可空，默认 http://公网地址:21114）','set.api_ph':'可空',
'set.mirror_label':'GitHub 加速镜像前缀（可空，下载官方客户端模板时优先使用；内置多个公共镜像自动轮询，最后直连）',
'set.mirror_ph':'如 https://gh-proxy.com',
'set.hide':'在客户端隐藏服务器/密钥设置（通过心跳下发）',
'set.allowreg':'允许开放注册（任何人可自助注册账号）',
'set.allowreg_note':'关闭后仅管理员可建号；公网部署建议关闭。',
'set.allowrc':'允许远程修改配置（通过心跳下发到所有客户端）',
'set.allowrc_note':'开启后控制端可改被控端密码与配置，仅限自有设备开启。',
'set.mustlogin':'必须登录（所有客户端必须登录后才能连接）',
'set.mustlogin_note':'开启后未登录的客户端无法连接；纯 ID+Key 部署请勿开启。',
'set.save':'保存设置','set.unsaved':'有未保存更改','set.saved':'已保存','set.load_fail':'加载设置失败，请刷新重试',
'set.load_fail2':'加载设置失败：','set.ports_title':'监听端口（当前生效值）',
'set.ports_loading':'读取中…',
'set.ports_desc':'端口由启动参数决定，不在这里改：编辑程序目录下的 server.env（没有就从 server.env.example 复制一份），改 HBBS_PORT / HBBR_PORT / API_PORT / RELAY_SERVERS 后重启服务端。改端口后必须重新生成客户端（新客户端才会带新端口），并更新路由器端口转发；已生成的旧客户端会连不上新端口。换端口只能躲开针对默认端口的批量扫描，真正的安全仍靠服务器密钥与账号登录——知道新端口的人仍可注册 ID。',
'set.ports_rendezvous':'中继/ID：','set.ports_nat':'（NAT 测试 ','set.ports_ws':'，WebSocket ',
'set.ports_relay':'）｜中继：','set.ports_api':'）｜API：','set.ports_console':'｜控制台（独立监听）：',
'set.ports_same':'（与 API 同端口）','set.ports_tls':'｜HTTPS：已启用',
'set.svc_title':'系统服务（Ubuntu）',
'set.svc_desc':'在程序目录执行下面命令，把服务端注册为 systemd 服务：开机自启、崩溃自动重启。服务跑的就是 start.sh，所以 server.env 里的端口与中继配置同样生效；升级时只需替换 hbbs / hbbr 两个文件，不用重装服务。',
'set.svc_remove':'# 移除服务','set.svc_logs':'# 看服务日志',
'set.tpl_title':'官方客户端模板','set.tpl_checking':'检查中…',
'set.tpl_ver_label':'版本（可空 = 最新版）','set.tpl_ver_ph':'如 1.4.2',
'set.tpl_btn':'下载/更新模板',
'set.tpl_desc':'模板是官方 RustDesk Windows 安装程序，生成客户端时会在其基础上改文件名注入配置，不修改程序本身。下载会自动在多个 GitHub 加速镜像与直连之间切换（某个源太慢会自动换下一个）。',
'set.tpl_ready':'已就绪：','set.tpl_not_dl':'未下载（生成客户端前需要先下载）',
'set.tpl_downloading':'正在下载官方客户端模板','set.tpl_speed':' · 速度 ',
'set.tpl_source':' · 来源：','set.tpl_done':'下载完成','set.tpl_failed':'下载失败：',
'set.tpl_start_failed':'启动下载失败：','set.tpl_downloading2':'正在下载…','set.tpl_uptodate':'已是最新版本（{v}），无需下载',
'set.upd_title':'服务端版本更新','set.upd_loading':'读取中…','set.upd_check':'检测更新','set.upd_prerelease':'检测预览版',
'set.upd_desc':'更新包来自本项目的 GitHub Releases，按当前平台自动选择。GitHub 加速用的是上方「GitHub 加速镜像前缀」设置，未配置时用内置镜像链。下载完成后新文件先暂存，点「立即重启」后由启动器（rdsvc / start.sh / start.ps1 / systemd）在重启时替换生效；直接运行 hbbs（无启动器托管）时，需手动把 hbbs.new / hbbr.new 改名覆盖原文件后再启动。',
'set.upd_load_fail':'版本信息加载失败，请刷新重试','set.upd_load_fail2':'版本信息加载失败：',
'set.upd_current':'当前版本：','set.upd_base':'（上游基底 ','set.upd_platform':'）｜平台：',
'set.upd_staged':'｜已暂存 ','set.upd_staged2':'，重启后生效','set.upd_check_fail':'检测失败',
'set.upd_latest':'已是最新版本（最新：','set.upd_latest2':'）。',
'set.upd_notes_na':'更新日志暂不可用（本次检测未能获取到更新说明，可稍后重试）。',
'set.upd_no_notes':'暂无更新说明。','set.upd_found':'发现新版本：',
'set.upd_released':'（发布于 ','set.upd_to':'更新到 ',
'set.upd_confirm':'确定更新到 {v} 吗？将从 GitHub 下载新版安装包（约 35 MB），下载完成后需重启服务端生效。',
'set.upd_check_netfail':'检测失败：网络错误或检测超时，请重试','set.upd_start_failed':'启动下载失败',
'set.upd_extracting':'正在解压并暂存…','set.upd_failed':'更新失败：',
'set.upd_staged_msg':'已暂存 {v}，重启后生效。','set.upd_restart':'立即重启',
'set.upd_restart_note':'重启后服务会短暂中断，页面会在新版本起来后自动刷新。',
'set.upd_restart_confirm':'确定立即重启服务端以应用 {v} 吗？正在进行的连接会中断。',
'set.upd_restart_failed':'重启失败','set.upd_restarting':'正在重启…等待新版本响应后自动刷新。',
'set.upd_timeout':'等待超时，服务可能未自动恢复。请检查服务端是否在运行（直接运行 hbbs 时需手动启动），然后刷新页面。',
'relay.regpage.title':'中继节点注册','relay.regpage.valid':'注册链接有效。在中继机器的安装目录下运行以下命令完成注册。',
'relay.regpage.used':'此注册链接已被使用。请在控制台重新生成一个注册链接。',
'relay.regpage.expired':'此注册链接已过期。请在控制台重新生成一个注册链接。',
'relay.regpage.invalid':'注册链接无效。请检查链接是否完整，或在控制台重新生成。',
'relay.regpage.cmd_hint':'在中继机器上，进入 relay-agent 与 hbbr 所在目录，运行：',
'relay.regpage.copy':'复制命令','relay.regpage.copied':'已复制',
'relay.regpage.warn':'此链接含注册密钥，相当于凭证：注册完成后即失效，请勿转发或公开。',
'relay.regpage.win_hint':'Windows 上同样在 relay-agent.exe 所在目录运行此命令（PowerShell 或 cmd）。',
'relay.title':'中继节点','relay.badge':'中继',
'relay.desc':'中继节点由常驻代理（relay-agent）管理：代理注册后每 20 秒心跳上报状态，控制台下发的配置随心跳响应加密回传。注册只建立管理关系，不会自动把节点加入中继轮询列表；在节点详情页可手动加入或移除轮询。',
'relay.label':'备注（可选）','relay.label_ph':'如：香港中继','relay.expires':'有效期（小时，1–168）',
'relay.gen':'生成注册链接','relay.gen_fail':'生成失败',
'relay.link_once':'注册链接只显示一次，请立即复制并妥善保管：',
'relay.link_expires':'有效期至 ','relay.cmd_label':'在中继机器上运行：',
'relay.links_title':'待使用的注册链接','relay.links_empty':'暂无待使用的注册链接',
'relay.links_created':'生成时间','relay.links_expires':'过期时间','relay.links_used':'已使用',
'relay.links_revoke':'吊销','relay.links_revoke_confirm':'确定吊销这个注册链接吗？',
'relay.empty':'暂无中继节点','relay.node':'节点','relay.status':'状态','relay.address':'地址',
'relay.last_ip':'上次来源 IP','relay.agent_ver':'代理版本','relay.hbbr_ver':'hbbr 版本',
'relay.hbbr_running':'hbbr 运行中','relay.hbbr_down':'hbbr 未运行','relay.started_at':'hbbr 启动时间',
'relay.last_hb':'最后心跳','relay.sessions':'会话数','relay.throughput':'吞吐',
'relay.key_done':'密钥已交付','relay.key_pending':'密钥未交付','relay.cfg_ver':'配置版本',
'relay.pending_cmd':'待执行命令','relay.detail_back':'← 返回节点列表','relay.cfg_title':'下发配置',
'relay.port':'监听端口','relay.limit_speed':'限速 LIMIT_SPEED（Mb/s）',
'relay.limit_total':'总带宽 TOTAL_BANDWIDTH（Mb/s）','relay.limit_single':'单连接带宽 SINGLE_BANDWIDTH（Mb/s）',
'relay.default_hint':'留空表示 hbbr 默认值（32 / 1024 / 128）','relay.push':'下发配置',
'relay.push_ok':'配置已下发，将在下次心跳（20 秒内）生效。','relay.push_fail':'下发失败',
'relay.restart':'重启 hbbr','relay.restart_confirm':'确定远程重启该节点的 hbbr 吗？该节点上正在进行的中继会话会中断。',
'relay.restart_ok':'重启命令已下发，将在下次心跳执行。','relay.delete':'删除节点',
'relay.delete_confirm':'确定删除节点 {n} 吗？删除后该节点的凭证立即失效，代理将停止心跳（hbbr 本身继续运行，需在中继机器上手动停止）。',
'relay.load_fail':'加载中继节点失败','relay.online':'● 在线','relay.offline':'● 离线',
'relay.unknown_time':'未知','relay.never':'从未',
'relay.port_change_note':'改端口会重启 hbbr（会话中断）；只改限速时即时生效，不重启。',
'relay.rotation':'轮询状态','relay.rotation_in':'在轮询中','relay.rotation_out':'未加入轮询',
'relay.rotation_add':'加入轮询列表','relay.rotation_remove':'从轮询移除',
'relay.rotation_restart_hint':'已写入 server.env，重启服务端后生效',
'aud.title':'审计日志','aud.desc':'被控端上报的审计记录：连接会话、文件传输与告警。用户名来自设备绑定，未绑定设备只显示 ID。',
'aud.tab_conn':'连接','aud.tab_file':'文件传输','aud.tab_alarm':'告警','aud.export':'导出 CSV','aud.col_time':'时间',
'aud.disconnect':'断开','aud.disconnect_confirm':'确认断开这条会话？','aud.disconnect_sent':'已下发，被控端将在数秒内断开会话',
'audf.send':'传出','audf.recv':'传入','audf.col_dir':'方向','audf.col_path':'路径','audf.col_files':'文件',
'auda.col_type':'类型','auda.col_source':'来源','auda.col_detail':'详情','auda.other':'其他告警',
'auda.t0':'IP 白名单拦截','auda.t1':'登录尝试超限（30 次）','auda.t2':'一分钟内多次登录尝试','auda.t6':'IPv6 前缀登录尝试超限','auda.t7':'终端 OS 登录退避','auda.t8':'终端 OS 登录并发限制','auda.t9':'会话范围违规','auda.t10':'ID 白名单拦截',
'aud.search_ph':'搜索控制端/被控端 ID、用户名、主机名','aud.search':'搜索','aud.refresh':'刷新',
'aud.range_today':'今天','aud.range_7d':'7 天','aud.range_30d':'30 天','aud.range_all':'全部',
'aud.from':'起始日期','aud.to':'结束日期',
'aud.col_started':'开始时间','aud.col_controller':'控制端','aud.col_controlled':'被控端',
'aud.col_ip':'控制端 IP','aud.col_relay':'中继/直连','aud.col_relay_server':'中继服务器','aud.col_duration':'时长','aud.col_status':'状态',
'aud.relayed':'中继','aud.direct':'直连','aud.unknown':'—','aud.open':'进行中','aud.closed':'已结束','aud.closed_stale':'（无关闭记录）','aud.closed_offline':'（设备离线）',
'aud.empty':'暂无审计记录。','aud.page':'第 {p} / {n} 页（共 {t} 条）','aud.prev':'上一页','aud.next':'下一页',
'about.title':'关于项目','about.intro':'自托管远程桌面服务端，内置账号体系、网页控制台、客户端生成、中继节点管理与连接审计。基于开源 RustDesk Server。','about.home_label':'项目主页：'
},en:{
'app.title':'RustDesk Server Console','app.logout':'Sign out','app.loading':'Loading…',
'search.ph':'Search devices / users / IP','search.devices':'Devices','search.users':'Users','search.empty':'No results',
'app.load_failed':'Load failed','app.colon':': ','app.period':'. ','app.retry':'Retry',
'app.po':'(','app.pc':')',
'app.unknown_err':'Unknown error','app.network_err':'Network error, please retry',
'app.op_failed':'Operation failed','app.failed':'Failed','app.copy':'Copy','app.copied':'Copied',
'app.copy_failed':'Copy failed','app.download':'Download','app.delete':'Delete','app.cancel':'Cancel','app.close':'Close','app.confirm':'Confirm','app.load_fail_refresh':'Failed to load. Check your network and refresh the page.',
'app.who_admin':' (admin)',
'auth.username':'Username','auth.password':'Password','auth.password_min':'Password (at least 6 characters)',
'auth.captcha':'Captcha','auth.cap_img_ph':'Enter the characters in the image',
'auth.cap_text_ph':'Enter the calculation result','auth.cap_refresh':'Click to refresh the captcha','auth.cap_aria':'Refresh captcha',
'auth.cap_alt':'Image captcha','auth.cap_loading':'Loading…','auth.cap_load_fail':'Failed to load, please retry',
'auth.cap_to_text':'Cannot read it? Switch to a text question','auth.cap_to_img':'Switch back to image captcha',
'auth.signin':'Sign in','auth.signup':'Register','auth.signin_fail':'Sign-in failed',
'auth.signup_fail':'Registration failed','auth.signup_title':'Create Account',
'auth.no_account':'No account? ','auth.first_admin':' (the first registered user becomes admin)',
'auth.has_account':'Already have an account? ','auth.network_err':'Network error. Check your connection and retry.',
'auth.login_page_title':'Sign in - RustDesk Server Console','auth.register_page_title':'Register - RustDesk Server Console',
'auth.oidc_title':'Sign in to RustDesk','auth.oidc_desc':'Sign in with your account, then return to the RustDesk client.','auth.oidc_device':'Device',
'auth.oidc_ok_title':'Signed in','auth.oidc_ok_desc':'Return to the RustDesk client; the sign-in will complete automatically. You can close this page.',
'pwd.title':'Change Password','pwd.old':'Current password','pwd.new':'New password','pwd.confirm':'Confirm new password',
'pwd.old_ph':'Your current password','pwd.new_ph':'New password (at least 6 characters)','pwd.confirm_ph':'Enter the new password again',
'pwd.submit':'Confirm change','pwd.ok':'Password changed. Other devices have been signed out; sign in again with the new password.',
'pwd.mismatch':'The new passwords do not match','pwd.empty_old':'Enter the current password','pwd.short':'The new password must be at least 6 characters',
'mfa.title':'Two-factor authentication','mfa.on':'On','mfa.off':'Off','mfa.enable':'Enable','mfa.disable':'Disable',
'mfa.scan':'Scan with an authenticator app, or enter the secret manually','mfa.secret':'Secret','mfa.code':'Code','mfa.code_ph':'6-digit code or recovery code',
'mfa.verify_enable':'Verify and enable','mfa.recovery':'Recovery codes','mfa.recovery_warn':'Recovery codes are shown only once. Save them somewhere safe. Each code works once.',
'mfa.download':'Download recovery codes','mfa.regen':'Regenerate recovery codes','mfa.left':'Recovery codes left','mfa.required':'The admin requires MFA. Bind an authenticator first.',
'mfa.set_required':'Require MFA (all users must bind an authenticator)','mfa.reset':'Reset MFA','mfa.reset_confirm':'Reset MFA for {n}? They will need to bind again.',
'link.title':'Link Check','link.relays':'Relay nodes {o}/{t} online','link.no_relay':'No relay nodes registered; sessions use the local relay or direct connections.',
'link.hbbr_down':'The relay process is not running on {n} online node(s); check node status.','link.rotation':'{n} rotation entries',
'link.rotation_empty':'Rotation list is empty; relay assignment uses the default address.','link.devices':'Devices {o}/{t} online',
'link.relayed':'{n} device(s) last connected via relay; the rest are direct or idle.','link.all_relayed':'Most devices connect via relay; check hole punching and port forwarding to cut latency.',
'relay.ai_prompt':'Copy AI deployment prompt','relay.ai_text':'Help me deploy a RustDesk relay node on this machine: 1) download and extract the relay node package (relay-agent and hbbr); 2) in the extracted directory run: {cmd}; 3) make sure the firewall allows TCP 21117 and 21119; 4) after registration, tell me the node name so I can add it to the rotation in the console. The registration link works once; do not forward it.',
'log.act.mfa_enable':'Enable MFA','log.act.mfa_disable':'Disable MFA','log.act.mfa_recovery':'Regenerate recovery codes','log.act.mfa_reset':'Reset MFA',
'nav.overview':'Overview','nav.devices':'Devices','nav.audit':'Audit Log','nav.users':'User Management','nav.tokens':'API keys',
'nav.genclient':'Generate Client','nav.settings':'Server Settings',
'nav.g_devices':'Devices & Audit','nav.g_manage':'Admin & Tools','nav.collapse':'Collapse sidebar',
'nav.expand':'Expand sidebar','nav.label':'Main navigation',
'nav.relays':'Relay Nodes','nav.logs':'Log Management',
'theme.light':'Light','theme.dark':'Dark','theme.system':'System',
'av.title':'Change Avatar','av.upload':'Upload Image','av.bad_image':'Could not read the image',
'log.op_title':'Operation Log','log.presence_title':'Device Log','log.presence_ph':'Device ID / username','log.event':'Event','log.user_ph':'Account','log.all_actions':'All actions','log.clear':'Clear','log.clear_confirm':'Clear the whole operation log? This cannot be undone.','log.empty':'No records','log.time':'Time','log.ip':'Source IP','log.action':'Action','log.detail':'Detail','log.srv_title':'Server Logs','log.srv_pick':'Pick a log file to view',
'log.act.login_ok':'Login OK','log.act.login_fail':'Login failed','log.act.logout':'Logout','log.act.change_password':'Change password','log.act.reset_password':'Reset password','log.act.create_user':'Create user','log.act.delete_user':'Delete user','log.act.settings_save':'Save settings','log.act.gen_client':'Generate client','log.act.delete_gen_client':'Delete generated client','log.act.delete_token':'Delete API key','log.act.delete_relay':'Delete relay node','log.act.unlock':'Unlock','log.act.oplog_clear':'Clear operation log','log.act.device_bind':'Bind device','log.act.device_unbind':'Unbind device',
'lock.title':'Locked IPs & Accounts','lock.empty':'No IPs or accounts are locked','lock.kind':'Type','lock.kind_ip':'IP','lock.kind_account':'Account','lock.key':'IP / Account','lock.until':'Locked Until','lock.level':'Level','lock.unlock':'Unlock','lock.admin_only':'Insufficient permissions!',
'lset.title':'Login Lockout','lset.strategy':'Lockout strategy','lset.ip_first':'IP first (public sources count toward IP, private toward account)','lset.both':'Count both IP and account','lset.ip_en':'Enable IP lockout','lset.ip_max':'IP failure limit','lset.ip_secs':'IP lock duration (seconds)','lset.acct_en':'Enable account lockout','lset.acct_max':'Account failure limit','lset.acct_secs':'Account base lock duration (seconds, doubles on repeat)','lset.window':'Failure counting window (seconds)','lset.retention':'Operation log retention days (0 = never auto-clean)',
'ov.users':'Registered users','ov.devices':'Bound devices','ov.dev_online':'Online {o} / {t} total','ov.peers':'Registered endpoints (hbbs)',
'ov.about':'About','ov.about_text':'In the client, fill in this server address under Settings → Network, or use a pre-configured installer from Generate Client, then sign in with an account. Devices are bound to their owner automatically via heartbeat after signing in.',
'ov.load_fail':'Failed to load the overview. Refresh and retry.','ov.load_fail2':'Failed to load the overview: ',
'dev.title':'Devices','dev.refresh':'Refresh','dev.updated':'Updated at ',
'dev.empty':'No devices yet.',
'dev.id':'Device ID','dev.status':'Status','dev.hostname':'Hostname','dev.os':'OS',
'dev.owner':'Owner','dev.version':'Version','dev.last_seen':'Last seen','dev.last_relay':'Last relay used','dev.online':'● Online',
'dev.offline':'● Offline','dev.unbound':'Unbound','dev.manual':'Manual','dev.owner_edit':'Edit','dev.owner_title':'Change Owner','dev.save':'Save','dev.filter_all':'All','dev.filter_online':'Online','dev.filter_offline':'Offline','dev.filter_unbound':'Unbound','dev.stale':'Data may be stale','dev.show_details':'Details','dev.hide_details':'Hide',
'usr.title':'User Management','usr.username':'Username','usr.role':'Role','usr.status':'Status',
'usr.created':'Registered','usr.actions':'Actions','usr.admin':'Admin','usr.regular':'Regular',
'usr.disabled':'Disabled','usr.active':'Active','usr.enable':'Enable','usr.disable':'Disable',
'usr.unadmin':'Remove admin','usr.make_admin':'Make admin','usr.reset_pwd':'Reset password','usr.disable_confirm':'Disable {n}? The account will no longer be able to sign in.','usr.admin_confirm':'Make {n} an admin? Admins can manage all settings and users.','usr.unadmin_confirm':'Remove admin rights from {n}?',
'usr.delete_confirm':'Delete user {n}? The account will no longer be able to sign in, its devices will become unbound, and its API keys will be revoked. This cannot be undone.',
'usr.pwd_prompt':'Set a new password for {n} (at least 6 characters)','usr.pwd_reset':'Password reset',
'usr.create':'Create user','usr.create_submit':'Create','usr.password':'Password','usr.new_name_ph':'Username (3-32 letters, digits, _-.)','usr.new_pass_ph':'Password (at least 6 characters)','usr.created_ok':'User created',
'tok.title':'API keys (for third-party integrations)','tok.desc1':'Send requests with',
'tok.desc2':'to call the management APIs. An API key is shown only once, when created.',
'tok.remark':'Remark','tok.remark_ph':'e.g. internal system','tok.create':'Add API key',
'tok.created':'Created','tok.last_used':'Last used','tok.revoke':'Revoke','tok.empty':'No API keys yet',
'tok.new_label':'New API key (shown only once, please save it):',
'tok.revoke_confirm':'Revoke API key “{n}”? Applications using it will immediately lose access. This cannot be undone.',
'tok.revoke_failed':'Failed to revoke','tok.save_remark':'Save remark',
'gen.title':'Generate Pre-configured Client',
'gen.desc':'The generated installer has this server address and key built in (encoded in the file name; the server and key settings are hidden in the client UI). Share the download link with users; they can sign in with their account right after installing.',
'gen.label':'Remark (optional)','gen.label_ph':'e.g. office PC','gen.btn':'Generate Windows Client',
'gen.file':'File','gen.remark':'Remark','gen.by':'Created by','gen.time':'Created',
'gen.link':'Download link',
'gen.empty_admin':'Nothing generated yet. Fill in the public address in Server Settings and download the template first.',
'gen.empty_user':'Nothing generated yet. An admin must fill in the public address in Server Settings and download the template first.',
'gen.failed':'Generation failed',
'gen.delete_confirm':'Delete the generated client “{n}”? Issued download links will stop working immediately. This cannot be undone.',
'gen.delete_failed':'Failed to delete',
'cfg.title':'Manual Configuration for Official Client',
'cfg.desc':'Users who already have the official RustDesk client installed do not need the installer above: fill in the four fields below in the official client under Settings → Network, save, and sign in with an account on this server. The values shown here are identical to the configuration built into generated clients.',
'cfg.unconfigured_admin':'The public address has not been filled in under Server Settings; the client configuration will appear here once it is set.',
'cfg.unconfigured_user':'The admin has not filled in the public server address, so the client configuration cannot be shown yet.',
'cfg.host':'ID Server','cfg.relay':'Relay Server','cfg.api':'API Server','cfg.key':'Key',
'cfg.copy_all':'Copy Configuration',
'cfg.copy_hint':'After copying, tap the paste icon in Settings → Network of the official client to import the whole configuration; no need to fill in each field.',
'cfg.qr_hint':'In the Android client, tap the scan icon on the Server Settings page to import the configuration by scanning this code.',
'dl.title':'Other Platform Downloads',
'dl.desc':'For other platforms, download the official RustDesk client, install it, then fill in the server address and key from “Manual Configuration for Official Client” above to sign in with an account on this server. Direct links are shown by default; check “Use mirror” to switch to accelerated links via a GitHub mirror (iOS uses the App Store link and is unaffected).',
'dl.mirror':'Use mirror','dl.empty':'No downloadable version available.',
'dl.latest':'Latest official version: ','dl.platform':'Platform','dl.file':'File',
'dl.download':'Download','dl.official':'Official download','dl.mirror_link':'Mirror download',
'dl.appstore':'App Store',
'set.title':'Server Settings','set.host_label':'Public server address (domain or IP, no port; required for generating clients)',
'set.host_ph':'e.g. rd.example.com or 203.0.113.10',
'set.api_label':'API URL override (optional; default http://<public address>:21114)','set.api_ph':'Optional',
'set.mirror_label':'GitHub mirror prefix (optional; used first when downloading the official client template; built-in public mirrors are tried automatically, then direct)',
'set.mirror_ph':'e.g. https://gh-proxy.com',
'set.hide':'Hide server/key settings in clients (pushed via heartbeat)',
'set.allowreg':'Allow open registration (anyone can self-register)',
'set.allowreg_note':'When off, only admins can create accounts; recommended off for public deployments.',
'set.allowrc':'Allow remote configuration changes (pushed to all clients via heartbeat)',
'set.allowrc_note':'When on, controllers can change the controlled side’s password and settings; only enable on your own devices.',
'set.mustlogin':'Require login (all clients must log in before connecting)',
'set.mustlogin_note':'When on, clients that are not logged in cannot connect; do not enable on ID+key-only deployments.',
'set.save':'Save Settings','set.unsaved':'Unsaved changes','set.saved':'Saved','set.load_fail':'Failed to load settings. Refresh and retry.',
'set.load_fail2':'Failed to load settings: ','set.ports_title':'Listening Ports (current values)',
'set.ports_loading':'Loading…',
'set.ports_desc':'Ports are decided by startup arguments, not changed here: edit server.env in the program directory (copy server.env.example if there is none), change HBBS_PORT / HBBR_PORT / API_PORT / RELAY_SERVERS, then restart the server. After changing ports you must regenerate clients (only new clients carry the new ports) and update router port forwarding; previously generated clients cannot reach the new ports. Changing ports only dodges bulk scans aimed at the default ports; real security still comes from the server key and account sign-in — anyone who knows the new port can still register an ID.',
'set.ports_rendezvous':'Relay/ID: ','set.ports_nat':' (NAT test ','set.ports_ws':', WebSocket ',
'set.ports_relay':') | Relay: ','set.ports_api':') | API: ','set.ports_console':' | Console (separate listener): ',
'set.ports_same':' (same port as API)','set.ports_tls':' | HTTPS: enabled',
'set.svc_title':'System Service (Ubuntu)',
'set.svc_desc':'Run the commands below in the program directory to register the server as a systemd service: auto-start on boot, auto-restart on crash. The service runs start.sh, so the ports and relay settings in server.env apply; when upgrading, just replace the hbbs / hbbr binaries — no need to reinstall the service.',
'set.svc_remove':'# Remove the service','set.svc_logs':'# View service logs',
'set.tpl_title':'Official Client Template','set.tpl_checking':'Checking…',
'set.tpl_ver_label':'Version (empty = latest)','set.tpl_ver_ph':'e.g. 1.4.2',
'set.tpl_btn':'Download/Update Template',
'set.tpl_desc':'The template is the official RustDesk Windows installer; generating a client injects the configuration by renaming it, without modifying the program itself. Downloads automatically switch between several GitHub mirrors and direct access (a slow source is skipped for the next one).',
'set.tpl_ready':'Ready: ','set.tpl_not_dl':'Not downloaded (download it before generating clients)',
'set.tpl_downloading':'Downloading the official client template','set.tpl_speed':' · Speed ',
'set.tpl_source':' · Source: ','set.tpl_done':'Download complete','set.tpl_failed':'Download failed: ',
'set.tpl_start_failed':'Failed to start download: ','set.tpl_downloading2':'Downloading…','set.tpl_uptodate':'Already the latest version ({v}), no download needed',
'set.upd_title':'Server Update','set.upd_loading':'Loading…','set.upd_check':'Check for Updates','set.upd_prerelease':'Include prereleases',
'set.upd_desc':'Update packages come from this project’s GitHub Releases and are selected automatically for the current platform. GitHub acceleration uses the “GitHub mirror prefix” setting above, or the built-in mirror chain when unset. After downloading, the new files are staged; clicking “Restart Now” lets the launcher (rdsvc / start.sh / start.ps1 / systemd) replace them during restart. If you run hbbs directly (no launcher), rename hbbs.new / hbbr.new over the original files manually before starting.',
'set.upd_load_fail':'Failed to load version info. Refresh and retry.','set.upd_load_fail2':'Failed to load version info: ',
'set.upd_current':'Current version: ','set.upd_base':' (upstream base ','set.upd_platform':') | Platform: ',
'set.upd_staged':' | Staged ','set.upd_staged2':', takes effect after restart','set.upd_check_fail':'Detection failed',
'set.upd_latest':'Already up to date (latest: ','set.upd_latest2':').',
'set.upd_notes_na':'Release notes unavailable (could not be fetched this time; please retry later).',
'set.upd_no_notes':'No release notes.','set.upd_found':'New version available: ',
'set.upd_released':' (released ','set.upd_to':'Update to ',
'set.upd_confirm':'Update to {v}? The new package (about 35 MB) will be downloaded from GitHub, and the server must be restarted to apply it.',
'set.upd_check_netfail':'Detection failed: network error or timeout, please retry','set.upd_start_failed':'Failed to start download',
'set.upd_extracting':'Extracting and staging…','set.upd_failed':'Update failed: ',
'set.upd_staged_msg':'Staged {v}; it will take effect after restart.','set.upd_restart':'Restart Now',
'set.upd_restart_note':'The service will be briefly interrupted during the restart; the page will refresh automatically once the new version is up.',
'set.upd_restart_confirm':'Restart the server now to apply {v}? Active connections will be interrupted.',
'set.upd_restart_failed':'Restart failed','set.upd_restarting':'Restarting… waiting for the new version to respond, then refreshing automatically.',
'set.upd_timeout':'Timed out waiting; the service may not have recovered automatically. Check whether the server is running (start hbbs manually if you run it directly), then refresh the page.',
'relay.regpage.title':'Relay Node Registration','relay.regpage.valid':'This registration link is valid. Run the following command in the relay installation directory to complete registration.',
'relay.regpage.used':'This registration link has already been used. Please generate a new one in the console.',
'relay.regpage.expired':'This registration link has expired. Please generate a new one in the console.',
'relay.regpage.invalid':'This registration link is invalid. Check the link, or generate a new one in the console.',
'relay.regpage.cmd_hint':'On the relay host, enter the directory containing relay-agent and hbbr, then run:',
'relay.regpage.copy':'Copy command','relay.regpage.copied':'Copied',
'relay.regpage.warn':'This link contains a registration secret — treat it as a credential. It expires once registration completes; do not forward or publish it.',
'relay.regpage.win_hint':'On Windows, run the same command in the directory containing relay-agent.exe (PowerShell or cmd).',
'relay.title':'Relay Nodes','relay.badge':'Relay',
'relay.desc':'Relay nodes are managed by a resident agent (relay-agent): after registration the agent heartbeats every 20 s, and configuration pushed from the console is returned encrypted in the heartbeat response. Registration only establishes management; it does not add the node to the relay rotation list — add or remove nodes from rotation on the node detail page.',
'relay.label':'Label (optional)','relay.label_ph':'e.g. Hong Kong relay','relay.expires':'Validity (hours, 1–168)',
'relay.gen':'Generate registration link','relay.gen_fail':'Failed to generate',
'relay.link_once':'The registration link is shown only once — copy it now and keep it safe:',
'relay.link_expires':'Valid until ','relay.cmd_label':'Run on the relay host:',
'relay.links_title':'Unused registration links','relay.links_empty':'No unused registration links',
'relay.links_created':'Created','relay.links_expires':'Expires','relay.links_used':'Used',
'relay.links_revoke':'Revoke','relay.links_revoke_confirm':'Revoke this registration link?',
'relay.empty':'No relay nodes yet','relay.node':'Node','relay.status':'Status','relay.address':'Address',
'relay.last_ip':'Last source IP','relay.agent_ver':'Agent version','relay.hbbr_ver':'hbbr version',
'relay.hbbr_running':'hbbr running','relay.hbbr_down':'hbbr not running','relay.started_at':'hbbr started at',
'relay.last_hb':'Last heartbeat','relay.sessions':'Sessions','relay.throughput':'Throughput',
'relay.key_done':'Key delivered','relay.key_pending':'Key not delivered','relay.cfg_ver':'Config version',
'relay.pending_cmd':'Pending command','relay.detail_back':'← Back to node list','relay.cfg_title':'Push configuration',
'relay.port':'Listen port','relay.limit_speed':'Speed limit LIMIT_SPEED (Mb/s)',
'relay.limit_total':'Total bandwidth TOTAL_BANDWIDTH (Mb/s)','relay.limit_single':'Per-connection bandwidth SINGLE_BANDWIDTH (Mb/s)',
'relay.default_hint':'Leave empty for the hbbr default (32 / 1024 / 128)','relay.push':'Push configuration',
'relay.push_ok':'Configuration pushed; it takes effect at the next heartbeat (within 20 s).','relay.push_fail':'Failed to push',
'relay.restart':'Restart hbbr','relay.restart_confirm':'Restart hbbr on this node? Active relay sessions on the node will drop.',
'relay.restart_ok':'Restart command queued; it runs at the next heartbeat.','relay.delete':'Delete node',
'relay.delete_confirm':'Delete node {n}? Its credential is revoked immediately and the agent stops heartbeating (hbbr itself keeps running — stop it on the relay host if needed).',
'relay.load_fail':'Failed to load relay nodes','relay.online':'● Online','relay.offline':'● Offline',
'relay.unknown_time':'Unknown','relay.never':'Never',
'relay.port_change_note':'Changing the port restarts hbbr (sessions drop); changing only the limits applies live without a restart.',
'relay.rotation':'Rotation status','relay.rotation_in':'In rotation','relay.rotation_out':'Not in rotation',
'relay.rotation_add':'Add to rotation','relay.rotation_remove':'Remove from rotation',
'relay.rotation_restart_hint':'Saved to server.env; restart the server to apply',
'aud.title':'Audit Log','aud.desc':'Audit records reported by controlled devices: connection sessions, file transfers and alarms. Usernames come from device binding; unbound devices show only their ID.',
'aud.tab_conn':'Connections','aud.tab_file':'File Transfers','aud.tab_alarm':'Alarms','aud.export':'Export CSV','aud.col_time':'Time',
'aud.disconnect':'Disconnect','aud.disconnect_confirm':'Disconnect this session?','aud.disconnect_sent':'Sent — the device will close the session within seconds',
'audf.send':'Sent','audf.recv':'Received','audf.col_dir':'Direction','audf.col_path':'Path','audf.col_files':'Files',
'auda.col_type':'Type','auda.col_source':'Source','auda.col_detail':'Details','auda.other':'Other alarm',
'auda.t0':'IP whitelist block','auda.t1':'Too many login attempts (30)','auda.t2':'Multiple login attempts within a minute','auda.t6':'Too many login attempts from an IPv6 prefix','auda.t7':'Terminal OS login backoff','auda.t8':'Terminal OS login concurrency limit','auda.t9':'Session scope violation','auda.t10':'ID whitelist block',
'aud.search_ph':'Search controller/controlled ID, username, hostname','aud.search':'Search','aud.refresh':'Refresh',
'aud.range_today':'Today','aud.range_7d':'7 days','aud.range_30d':'30 days','aud.range_all':'All',
'aud.from':'From','aud.to':'To',
'aud.col_started':'Started','aud.col_controller':'Controller','aud.col_controlled':'Controlled',
'aud.col_ip':'Controller IP','aud.col_relay':'Relay/Direct','aud.col_relay_server':'Relay Server','aud.col_duration':'Duration','aud.col_status':'Status',
'aud.relayed':'Relay','aud.direct':'Direct','aud.unknown':'—','aud.open':'In progress','aud.closed':'Ended','aud.closed_stale':'(no close record)','aud.closed_offline':'(device offline)',
'aud.empty':'No audit records yet.','aud.page':'Page {p} / {n} ({t} total)','aud.prev':'Previous','aud.next':'Next',
'about.title':'About','about.intro':'Self-hosted remote desktop server with built-in accounts, web console, client generation, relay management, and connection audit. Based on open-source RustDesk Server.','about.home_label':'Project homepage: '
}};
function curLang(){try{const l=localStorage.getItem('rdp-lang');return l==='en'?'en':'zh';}catch(e){return 'zh';}}
function t(k){const d=I18N[curLang()]||I18N.zh;if(d[k]!=null)return d[k];if(I18N.zh[k]!=null)return I18N.zh[k];return k;}
function applyI18n(){
  const l=curLang();document.documentElement.lang=l;
  document.querySelectorAll('[data-i18n]').forEach(el=>{const v=t(el.getAttribute('data-i18n'));if(v)el.textContent=v;});
  document.querySelectorAll('[data-i18n-ph]').forEach(el=>{el.placeholder=t(el.getAttribute('data-i18n-ph'));});
  document.querySelectorAll('[data-i18n-title]').forEach(el=>{el.title=t(el.getAttribute('data-i18n-title'));});
  document.querySelectorAll('[data-i18n-aria]').forEach(el=>{el.setAttribute('aria-label',t(el.getAttribute('data-i18n-aria')));});
  document.querySelectorAll('[data-i18n-alt]').forEach(el=>{el.alt=t(el.getAttribute('data-i18n-alt'));});
  document.querySelectorAll('.langbtn').forEach(b=>b.classList.toggle('active',b.getAttribute('data-lang')===l));
  if(window.__pageTitleKey){const ti=t(window.__pageTitleKey);if(ti&&ti!==window.__pageTitleKey)document.title=ti;}
}
function setLang(l){try{localStorage.setItem('rdp-lang',l==='en'?'en':'zh');}catch(e){}applyI18n();if(window.__onLangChange)window.__onLangChange();}
document.addEventListener('click',e=>{const b=e.target.closest?e.target.closest('.langbtn'):null;if(b)setLang(b.getAttribute('data-lang'));});
document.addEventListener('DOMContentLoaded',applyI18n);
</script>"#;

fn page(title: &str, body: &str) -> String {
    format!(
        "<!doctype html><html lang=\"zh\" data-theme=\"system\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><link rel=\"icon\" type=\"image/png\" href=\"/favicon.ico\"><title>{title}</title><script>try{{document.documentElement.dataset.theme=localStorage.getItem('rdp-theme')||'system';}}catch(e){{}}</script><style>{CSS}</style></head><body>{I18N_JS}{body}</body></html>"
    )
}

pub fn login_page() -> String {
    page(
        "登录 - RustDesk 服务控制台",
        r#"<div class="center"><div class="langrow"><button type="button" class="langbtn ghost" data-lang="zh">中文</button><button type="button" class="langbtn ghost" data-lang="en">English</button></div><div class="card"><h1 class="auth-brand"><img class="auth-logo" src="/logo.png" alt="" aria-hidden="true"><span data-i18n="app.title">RustDesk 服务控制台</span></h1>
<div class="err" id="err"></div>
<label data-i18n="auth.username">用户名</label><input id="u" autocomplete="username">
<label data-i18n="auth.password">密码</label><input id="p" type="password" autocomplete="current-password">
<label data-i18n="auth.captcha">验证码</label><div class="cap"><input id="c" autocomplete="off" placeholder="输入图片中的字符" data-i18n-ph="auth.cap_img_ph"><button type="button" id="capbtn" class="capbtn" title="点击刷新验证码" data-i18n-title="auth.cap_refresh" aria-label="刷新验证码" data-i18n-aria="auth.cap_aria"><img id="cap" src="/api/captcha" alt="图片验证码" data-i18n-alt="auth.cap_alt"></button><span id="capq" class="capq" style="display:none"></span></div>
<p class="muted"><button type="button" id="capmode" class="linkbtn">看不清？改用文字题</button></p>
<div id="mfa-step" style="display:none"><label data-i18n="mfa.code">验证码</label><input id="mfa-code" autocomplete="one-time-code" inputmode="numeric" placeholder="6 位验证码或恢复码" data-i18n-ph="mfa.code_ph"></div>
<button id="btn" style="width:100%" data-i18n="auth.signin">登录</button>
<p class="muted"><span data-i18n="auth.no_account">没有账号？</span><a href="/console/register" data-i18n="auth.signup">注册</a><span data-i18n="auth.first_admin">（首个注册用户自动成为管理员）</span></p>
</div></div>
<script>
window.__pageTitleKey='auth.login_page_title';
const cap=document.getElementById('cap');
const capq=document.getElementById('capq');
let textMode=false;
async function loadTextCap(){capq.textContent=t('auth.cap_loading');try{const r=await fetch('/api/captcha?mode=text');const j=await r.json();capq.textContent=j.question||t('auth.cap_load_fail');}catch(e){capq.textContent=t('auth.cap_load_fail');}}
function refreshCap(){if(textMode){loadTextCap();}else{cap.src='/api/captcha?t='+Date.now();}}
document.getElementById('capbtn').onclick=refreshCap;
function syncCapMode(){document.getElementById('c').placeholder=textMode?t('auth.cap_text_ph'):t('auth.cap_img_ph');document.getElementById('capbtn').style.display=textMode?'none':'';capq.style.display=textMode?'':'none';document.getElementById('capmode').textContent=textMode?t('auth.cap_to_img'):t('auth.cap_to_text');}
window.__onLangChange=syncCapMode;
document.getElementById('capmode').onclick=e=>{e.preventDefault();textMode=!textMode;document.getElementById('c').value='';syncCapMode();refreshCap();};
let mfaPending='';
document.getElementById('btn').onclick=async()=>{
  const btn=document.getElementById('btn'); if(btn.disabled)return; btn.disabled=true;
  try{
    if(mfaPending){
      const r=await fetch('/api/auth/mfa',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({pending:mfaPending,code:document.getElementById('mfa-code').value})});
      const j=await r.json();
      if(j.ok){location.href='/console';}else{document.getElementById('err').textContent=j.error||t('auth.signin_fail');btn.disabled=false;}
      return;
    }
    const r=await fetch('/api/auth/login',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({username:u.value,password:p.value,captcha:c.value})});
    const j=await r.json();
    if(j.ok){location.href='/console';}
    else if(j.mfa_required){mfaPending=j.pending;document.getElementById('mfa-step').style.display='';document.getElementById('err').textContent='';document.getElementById('mfa-code').focus();btn.disabled=false;}
    else{document.getElementById('err').textContent=j.error||t('auth.signin_fail');refreshCap();document.getElementById('c').value='';btn.disabled=false;}
  }catch(e){document.getElementById('err').textContent=t('auth.network_err');btn.disabled=false;}
};
document.getElementById('mfa-code').addEventListener('keydown',e=>{if(e.key==='Enter')btn.click();});
u.addEventListener('keydown',e=>{if(e.key==='Enter')btn.click();});
p.addEventListener('keydown',e=>{if(e.key==='Enter')btn.click();});
c.addEventListener('keydown',e=>{if(e.key==='Enter')btn.click();});
applyI18n();syncCapMode();
</script>"#,
    )
}

pub fn register_page() -> String {
    page(
        "注册 - RustDesk 服务控制台",
        r#"<div class="center"><div class="langrow"><button type="button" class="langbtn ghost" data-lang="zh">中文</button><button type="button" class="langbtn ghost" data-lang="en">English</button></div><div class="card"><h1 class="auth-brand"><img class="auth-logo" src="/logo.png" alt="" aria-hidden="true"><span data-i18n="auth.signup_title">注册账号</span></h1>
<div class="err" id="err"></div>
<label data-i18n="auth.username">用户名</label><input id="u" autocomplete="username">
<label data-i18n="auth.password_min">密码（至少 6 位）</label><input id="p" type="password" autocomplete="new-password">
<label data-i18n="auth.captcha">验证码</label><div class="cap"><input id="c" autocomplete="off" placeholder="输入图片中的字符" data-i18n-ph="auth.cap_img_ph"><button type="button" id="capbtn" class="capbtn" title="点击刷新验证码" data-i18n-title="auth.cap_refresh" aria-label="刷新验证码" data-i18n-aria="auth.cap_aria"><img id="cap" src="/api/captcha" alt="图片验证码" data-i18n-alt="auth.cap_alt"></button><span id="capq" class="capq" style="display:none"></span></div>
<p class="muted"><button type="button" id="capmode" class="linkbtn">看不清？改用文字题</button></p>
<button id="btn" style="width:100%" data-i18n="auth.signup">注册</button>
<p class="muted"><span data-i18n="auth.has_account">已有账号？</span><a href="/console/login" data-i18n="auth.signin">登录</a></p>
</div></div>
<script>
window.__pageTitleKey='auth.register_page_title';
const cap=document.getElementById('cap');
const capq=document.getElementById('capq');
let textMode=false;
async function loadTextCap(){capq.textContent=t('auth.cap_loading');try{const r=await fetch('/api/captcha?mode=text');const j=await r.json();capq.textContent=j.question||t('auth.cap_load_fail');}catch(e){capq.textContent=t('auth.cap_load_fail');}}
function refreshCap(){if(textMode){loadTextCap();}else{cap.src='/api/captcha?t='+Date.now();}}
document.getElementById('capbtn').onclick=refreshCap;
function syncCapMode(){document.getElementById('c').placeholder=textMode?t('auth.cap_text_ph'):t('auth.cap_img_ph');document.getElementById('capbtn').style.display=textMode?'none':'';capq.style.display=textMode?'':'none';document.getElementById('capmode').textContent=textMode?t('auth.cap_to_img'):t('auth.cap_to_text');}
window.__onLangChange=syncCapMode;
document.getElementById('capmode').onclick=e=>{e.preventDefault();textMode=!textMode;document.getElementById('c').value='';syncCapMode();refreshCap();};
document.getElementById('btn').onclick=async()=>{
  const btn=document.getElementById('btn'); if(btn.disabled)return; btn.disabled=true;
  try{
    const r=await fetch('/api/auth/register',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({username:u.value,password:p.value,captcha:c.value})});
    const j=await r.json();
    if(j.ok){location.href='/console';}else{document.getElementById('err').textContent=j.error||t('auth.signup_fail');refreshCap();document.getElementById('c').value='';btn.disabled=false;}
  }catch(e){document.getElementById('err').textContent=t('auth.network_err');btn.disabled=false;}
};
u.addEventListener('keydown',e=>{if(e.key==='Enter')btn.click();});
p.addEventListener('keydown',e=>{if(e.key==='Enter')btn.click();});
c.addEventListener('keydown',e=>{if(e.key==='Enter')btn.click();});
applyI18n();syncCapMode();
</script>"#,
    )
}

fn esc_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

pub fn oidc_login_page(code: &str, err: &str, device_id: &str) -> String {
    let code = esc_html(code);
    let err_html = if err.is_empty() {
        String::new()
    } else {
        format!("<div class=\"err\">{}</div>", esc_html(err))
    };
    let device_html = if device_id.is_empty() {
        String::new()
    } else {
        format!(
            "<p class=\"muted\"><span data-i18n=\"auth.oidc_device\">设备</span> ID：{}</p>",
            esc_html(device_id)
        )
    };
    let mut body = format!(
        r#"<div class="center"><div class="langrow"><button type="button" class="langbtn ghost" data-lang="zh">中文</button><button type="button" class="langbtn ghost" data-lang="en">English</button></div><div class="card"><h1 data-i18n="auth.oidc_title">登录 RustDesk</h1>
<p class="muted" data-i18n="auth.oidc_desc">使用你的账号登录，登录后请返回 RustDesk 客户端。</p>
{device_html}
{err_html}
<form method="post" action="/oidc/login">
<input type="hidden" name="code" value="{code}">
<label data-i18n="auth.username">用户名</label><input name="username" autocomplete="username" required>
<label data-i18n="auth.password">密码</label><input name="password" type="password" autocomplete="current-password" required>
<label data-i18n="auth.captcha">验证码</label><div class="cap"><input name="captcha" id="c" autocomplete="off" placeholder="输入图片中的字符" data-i18n-ph="auth.cap_img_ph"><button type="button" id="capbtn" class="capbtn" title="点击刷新验证码" data-i18n-title="auth.cap_refresh" aria-label="刷新验证码" data-i18n-aria="auth.cap_aria"><img id="cap" src="/api/captcha" alt="图片验证码" data-i18n-alt="auth.cap_alt"></button><span id="capq" class="capq" style="display:none"></span></div>
<p class="muted"><button type="button" id="capmode" class="linkbtn">看不清？改用文字题</button></p>
<button style="width:100%" data-i18n="auth.signin">登录</button>
</form>
</div></div>"#
    );
    body.push_str(
        r#"<script>
window.__pageTitleKey='auth.oidc_title';
const cap=document.getElementById('cap');
const capq=document.getElementById('capq');
let textMode=false;
async function loadTextCap(){capq.textContent=t('auth.cap_loading');try{const r=await fetch('/api/captcha?mode=text');const j=await r.json();capq.textContent=j.question||t('auth.cap_load_fail');}catch(e){capq.textContent=t('auth.cap_load_fail');}}
function refreshCap(){if(textMode){loadTextCap();}else{cap.src='/api/captcha?t='+Date.now();}}
document.getElementById('capbtn').onclick=refreshCap;
function syncCapMode(){document.getElementById('c').placeholder=textMode?t('auth.cap_text_ph'):t('auth.cap_img_ph');document.getElementById('capbtn').style.display=textMode?'none':'';capq.style.display=textMode?'':'none';document.getElementById('capmode').textContent=textMode?t('auth.cap_to_img'):t('auth.cap_to_text');}
window.__onLangChange=syncCapMode;
document.getElementById('capmode').onclick=e=>{e.preventDefault();textMode=!textMode;document.getElementById('c').value='';syncCapMode();refreshCap();};
applyI18n();syncCapMode();
</script>"#,
    );
    page("登录 RustDesk", &body)
}

pub fn oidc_mfa_page(pending: &str, err: &str) -> String {
    let pending = esc_html(pending);
    let err_html = if err.is_empty() {
        String::new()
    } else {
        format!("<div class=\"err\">{}</div>", esc_html(err))
    };
    page(
        "登录 RustDesk",
        &format!(
            r#"<div class="center"><div class="langrow"><button type="button" class="langbtn ghost" data-lang="zh">中文</button><button type="button" class="langbtn ghost" data-lang="en">English</button></div><div class="card"><h1 data-i18n="auth.oidc_title">登录 RustDesk</h1>
{err_html}
<form method="post" action="/oidc/mfa">
<input type="hidden" name="pending" value="{pending}">
<label data-i18n="mfa.code">验证码</label><input name="code" autocomplete="one-time-code" inputmode="numeric" placeholder="6 位验证码或恢复码" data-i18n-ph="mfa.code_ph" required autofocus>
<button style="width:100%" data-i18n="auth.signin">登录</button>
</form>
</div></div>
<script>window.__pageTitleKey='auth.oidc_title';applyI18n();</script>"#
        ),
    )
}

pub fn oidc_success_page() -> String {
    page(
        "登录成功",
        r#"<div class="center"><div class="langrow"><button type="button" class="langbtn ghost" data-lang="zh">中文</button><button type="button" class="langbtn ghost" data-lang="en">English</button></div><div class="card"><h1 class="ok" data-i18n="auth.oidc_ok_title">登录成功</h1>
<p data-i18n="auth.oidc_ok_desc">请返回 RustDesk 客户端，登录状态会自动完成。可以关闭此页面。</p>
</div></div>
<script>window.__pageTitleKey='auth.oidc_ok_title';applyI18n();</script>"#,
    )
}

/// Landing page for a relay registration link. The link itself is
/// the credential (one-time token + link key in the URL), so the
/// page never logs or echoes the token/key — it only shows the
/// link's validity and the exact command to run on the relay host
/// (built in JS from location.href).
pub fn relay_register_page_html(status: &str) -> String {
    let (key, fallback) = match status {
        "valid" => (
            "relay.regpage.valid",
            "注册链接有效。在中继机器的安装目录下运行以下命令完成注册。",
        ),
        "used" => (
            "relay.regpage.used",
            "此注册链接已被使用。请在控制台重新生成一个注册链接。",
        ),
        "expired" => (
            "relay.regpage.expired",
            "此注册链接已过期。请在控制台重新生成一个注册链接。",
        ),
        _ => (
            "relay.regpage.invalid",
            "注册链接无效。请检查链接是否完整，或在控制台重新生成。",
        ),
    };
    let cls = if status == "valid" { "ok" } else { "err" };
    let cmd_block = if status == "valid" {
        r#"<p class="muted" data-i18n="relay.regpage.cmd_hint">在中继机器上，进入 relay-agent 与 hbbr 所在目录，运行：</p>
<pre id="cmd" class="changelog"></pre>
<p><button type="button" id="copybtn" data-i18n="relay.regpage.copy">复制命令</button></p>
<p class="muted" data-i18n="relay.regpage.warn">此链接含注册密钥，相当于凭证：注册完成后即失效，请勿转发或公开。</p>
<p class="muted" data-i18n="relay.regpage.win_hint">Windows 上同样在 relay-agent.exe 所在目录运行此命令（PowerShell 或 cmd）。</p>"#
    } else {
        ""
    };
    let mut body = format!(
        r#"<div class="center"><div class="langrow"><button type="button" class="langbtn ghost" data-lang="zh">中文</button><button type="button" class="langbtn ghost" data-lang="en">English</button></div><div class="card"><h1 data-i18n="relay.regpage.title">中继节点注册</h1>
<p class="{cls}" data-i18n="{key}">{fallback}</p>
{cmd_block}
</div></div>"#
    );
    body.push_str(
        r#"<script>
window.__pageTitleKey='relay.regpage.title';
var c=document.getElementById('cmd');
if(c){c.textContent='relay-agent register --link '+location.href;}
var b=document.getElementById('copybtn');
if(b){b.onclick=function(){var t=document.getElementById('cmd').textContent;function done(){b.textContent=t('relay.regpage.copied');setTimeout(function(){applyI18n();},2000);}if(navigator.clipboard&&navigator.clipboard.writeText){navigator.clipboard.writeText(t).then(done).catch(function(){fb();});}else{fb();}function fb(){var ta=document.createElement('textarea');ta.value=t;document.body.appendChild(ta);ta.select();try{document.execCommand('copy');}catch(e){}document.body.removeChild(ta);done();}};}
applyI18n();
</script>"#,
    );
    page("中继节点注册", &body)
}

pub fn console_page() -> String {
    page("RustDesk 服务控制台", CONSOLE_BODY)
}

const CONSOLE_BODY: &str = r#"
<script>
//---------------------------------------------------------------------
//
// QR Code Generator for JavaScript
//
// Copyright (c) 2009 Kazuhiko Arase
//
// URL: http://www.d-project.com/
//
// Licensed under the MIT license:
//  http://www.opensource.org/licenses/mit-license.php
//
// The word 'QR Code' is registered trademark of
// DENSO WAVE INCORPORATED
//  http://www.denso-wave.com/qrcode/faqpatent-e.html
//
//---------------------------------------------------------------------
//
// Vendored for the console and trimmed: the string renderers (table/SVG/
// img/ASCII), GIF data-URL support and createStringToBytes were removed;
// only the encoder core (addData/make/isDark/getModuleCount) is kept.
// Console payloads are pure ASCII, so the default stringToBytes is exact.

var qrcode = function() {

  //---------------------------------------------------------------------
  // qrcode
  //---------------------------------------------------------------------

  /**
   * qrcode
   * @param typeNumber 1 to 40
   * @param errorCorrectionLevel 'L','M','Q','H'
   */
  var qrcode = function(typeNumber, errorCorrectionLevel) {

    var PAD0 = 0xEC;
    var PAD1 = 0x11;

    var _typeNumber = typeNumber;
    var _errorCorrectionLevel = QRErrorCorrectionLevel[errorCorrectionLevel];
    var _modules = null;
    var _moduleCount = 0;
    var _dataCache = null;
    var _dataList = [];

    var _this = {};

    var makeImpl = function(test, maskPattern) {

      _moduleCount = _typeNumber * 4 + 17;
      _modules = function(moduleCount) {
        var modules = new Array(moduleCount);
        for (var row = 0; row < moduleCount; row += 1) {
          modules[row] = new Array(moduleCount);
          for (var col = 0; col < moduleCount; col += 1) {
            modules[row][col] = null;
          }
        }
        return modules;
      }(_moduleCount);

      setupPositionProbePattern(0, 0);
      setupPositionProbePattern(_moduleCount - 7, 0);
      setupPositionProbePattern(0, _moduleCount - 7);
      setupPositionAdjustPattern();
      setupTimingPattern();
      setupTypeInfo(test, maskPattern);

      if (_typeNumber >= 7) {
        setupTypeNumber(test);
      }

      if (_dataCache == null) {
        _dataCache = createData(_typeNumber, _errorCorrectionLevel, _dataList);
      }

      mapData(_dataCache, maskPattern);
    };

    var setupPositionProbePattern = function(row, col) {

      for (var r = -1; r <= 7; r += 1) {

        if (row + r <= -1 || _moduleCount <= row + r) continue;

        for (var c = -1; c <= 7; c += 1) {

          if (col + c <= -1 || _moduleCount <= col + c) continue;

          if ( (0 <= r && r <= 6 && (c == 0 || c == 6) )
              || (0 <= c && c <= 6 && (r == 0 || r == 6) )
              || (2 <= r && r <= 4 && 2 <= c && c <= 4) ) {
            _modules[row + r][col + c] = true;
          } else {
            _modules[row + r][col + c] = false;
          }
        }
      }
    };

    var getBestMaskPattern = function() {

      var minLostPoint = 0;
      var pattern = 0;

      for (var i = 0; i < 8; i += 1) {

        makeImpl(true, i);

        var lostPoint = QRUtil.getLostPoint(_this);

        if (i == 0 || minLostPoint > lostPoint) {
          minLostPoint = lostPoint;
          pattern = i;
        }
      }

      return pattern;
    };

    var setupTimingPattern = function() {

      for (var r = 8; r < _moduleCount - 8; r += 1) {
        if (_modules[r][6] != null) {
          continue;
        }
        _modules[r][6] = (r % 2 == 0);
      }

      for (var c = 8; c < _moduleCount - 8; c += 1) {
        if (_modules[6][c] != null) {
          continue;
        }
        _modules[6][c] = (c % 2 == 0);
      }
    };

    var setupPositionAdjustPattern = function() {

      var pos = QRUtil.getPatternPosition(_typeNumber);

      for (var i = 0; i < pos.length; i += 1) {

        for (var j = 0; j < pos.length; j += 1) {

          var row = pos[i];
          var col = pos[j];

          if (_modules[row][col] != null) {
            continue;
          }

          for (var r = -2; r <= 2; r += 1) {

            for (var c = -2; c <= 2; c += 1) {

              if (r == -2 || r == 2 || c == -2 || c == 2
                  || (r == 0 && c == 0) ) {
                _modules[row + r][col + c] = true;
              } else {
                _modules[row + r][col + c] = false;
              }
            }
          }
        }
      }
    };

    var setupTypeNumber = function(test) {

      var bits = QRUtil.getBCHTypeNumber(_typeNumber);

      for (var i = 0; i < 18; i += 1) {
        var mod = (!test && ( (bits >> i) & 1) == 1);
        _modules[Math.floor(i / 3)][i % 3 + _moduleCount - 8 - 3] = mod;
      }

      for (var i = 0; i < 18; i += 1) {
        var mod = (!test && ( (bits >> i) & 1) == 1);
        _modules[i % 3 + _moduleCount - 8 - 3][Math.floor(i / 3)] = mod;
      }
    };

    var setupTypeInfo = function(test, maskPattern) {

      var data = (_errorCorrectionLevel << 3) | maskPattern;
      var bits = QRUtil.getBCHTypeInfo(data);

      // vertical
      for (var i = 0; i < 15; i += 1) {

        var mod = (!test && ( (bits >> i) & 1) == 1);

        if (i < 6) {
          _modules[i][8] = mod;
        } else if (i < 8) {
          _modules[i + 1][8] = mod;
        } else {
          _modules[_moduleCount - 15 + i][8] = mod;
        }
      }

      // horizontal
      for (var i = 0; i < 15; i += 1) {

        var mod = (!test && ( (bits >> i) & 1) == 1);

        if (i < 8) {
          _modules[8][_moduleCount - i - 1] = mod;
        } else if (i < 9) {
          _modules[8][15 - i - 1 + 1] = mod;
        } else {
          _modules[8][15 - i - 1] = mod;
        }
      }

      // fixed module
      _modules[_moduleCount - 8][8] = (!test);
    };

    var mapData = function(data, maskPattern) {

      var inc = -1;
      var row = _moduleCount - 1;
      var bitIndex = 7;
      var byteIndex = 0;
      var maskFunc = QRUtil.getMaskFunction(maskPattern);

      for (var col = _moduleCount - 1; col > 0; col -= 2) {

        if (col == 6) col -= 1;

        while (true) {

          for (var c = 0; c < 2; c += 1) {

            if (_modules[row][col - c] == null) {

              var dark = false;

              if (byteIndex < data.length) {
                dark = ( ( (data[byteIndex] >>> bitIndex) & 1) == 1);
              }

              var mask = maskFunc(row, col - c);

              if (mask) {
                dark = !dark;
              }

              _modules[row][col - c] = dark;
              bitIndex -= 1;

              if (bitIndex == -1) {
                byteIndex += 1;
                bitIndex = 7;
              }
            }
          }

          row += inc;

          if (row < 0 || _moduleCount <= row) {
            row -= inc;
            inc = -inc;
            break;
          }
        }
      }
    };

    var createBytes = function(buffer, rsBlocks) {

      var offset = 0;

      var maxDcCount = 0;
      var maxEcCount = 0;

      var dcdata = new Array(rsBlocks.length);
      var ecdata = new Array(rsBlocks.length);

      for (var r = 0; r < rsBlocks.length; r += 1) {

        var dcCount = rsBlocks[r].dataCount;
        var ecCount = rsBlocks[r].totalCount - dcCount;

        maxDcCount = Math.max(maxDcCount, dcCount);
        maxEcCount = Math.max(maxEcCount, ecCount);

        dcdata[r] = new Array(dcCount);

        for (var i = 0; i < dcdata[r].length; i += 1) {
          dcdata[r][i] = 0xff & buffer.getBuffer()[i + offset];
        }
        offset += dcCount;

        var rsPoly = QRUtil.getErrorCorrectPolynomial(ecCount);
        var rawPoly = qrPolynomial(dcdata[r], rsPoly.getLength() - 1);

        var modPoly = rawPoly.mod(rsPoly);
        ecdata[r] = new Array(rsPoly.getLength() - 1);
        for (var i = 0; i < ecdata[r].length; i += 1) {
          var modIndex = i + modPoly.getLength() - ecdata[r].length;
          ecdata[r][i] = (modIndex >= 0)? modPoly.getAt(modIndex) : 0;
        }
      }

      var totalCodeCount = 0;
      for (var i = 0; i < rsBlocks.length; i += 1) {
        totalCodeCount += rsBlocks[i].totalCount;
      }

      var data = new Array(totalCodeCount);
      var index = 0;

      for (var i = 0; i < maxDcCount; i += 1) {
        for (var r = 0; r < rsBlocks.length; r += 1) {
          if (i < dcdata[r].length) {
            data[index] = dcdata[r][i];
            index += 1;
          }
        }
      }

      for (var i = 0; i < maxEcCount; i += 1) {
        for (var r = 0; r < rsBlocks.length; r += 1) {
          if (i < ecdata[r].length) {
            data[index] = ecdata[r][i];
            index += 1;
          }
        }
      }

      return data;
    };

    var createData = function(typeNumber, errorCorrectionLevel, dataList) {

      var rsBlocks = QRRSBlock.getRSBlocks(typeNumber, errorCorrectionLevel);

      var buffer = qrBitBuffer();

      for (var i = 0; i < dataList.length; i += 1) {
        var data = dataList[i];
        buffer.put(data.getMode(), 4);
        buffer.put(data.getLength(), QRUtil.getLengthInBits(data.getMode(), typeNumber) );
        data.write(buffer);
      }

      // calc num max data.
      var totalDataCount = 0;
      for (var i = 0; i < rsBlocks.length; i += 1) {
        totalDataCount += rsBlocks[i].dataCount;
      }

      if (buffer.getLengthInBits() > totalDataCount * 8) {
        throw 'code length overflow. ('
          + buffer.getLengthInBits()
          + '>'
          + totalDataCount * 8
          + ')';
      }

      // end code
      if (buffer.getLengthInBits() + 4 <= totalDataCount * 8) {
        buffer.put(0, 4);
      }

      // padding
      while (buffer.getLengthInBits() % 8 != 0) {
        buffer.putBit(false);
      }

      // padding
      while (true) {

        if (buffer.getLengthInBits() >= totalDataCount * 8) {
          break;
        }
        buffer.put(PAD0, 8);

        if (buffer.getLengthInBits() >= totalDataCount * 8) {
          break;
        }
        buffer.put(PAD1, 8);
      }

      return createBytes(buffer, rsBlocks);
    };

    _this.addData = function(data, mode) {

      mode = mode || 'Byte';

      var newData = null;

      switch(mode) {
      case 'Numeric' :
        newData = qrNumber(data);
        break;
      case 'Alphanumeric' :
        newData = qrAlphaNum(data);
        break;
      case 'Byte' :
        newData = qr8BitByte(data);
        break;
      case 'Kanji' :
        newData = qrKanji(data);
        break;
      default :
        throw 'mode:' + mode;
      }

      _dataList.push(newData);
      _dataCache = null;
    };

    _this.isDark = function(row, col) {
      if (row < 0 || _moduleCount <= row || col < 0 || _moduleCount <= col) {
        throw row + ',' + col;
      }
      return _modules[row][col];
    };

    _this.getModuleCount = function() {
      return _moduleCount;
    };

    _this.make = function() {
      if (_typeNumber < 1) {
        var typeNumber = 1;

        for (; typeNumber < 40; typeNumber++) {
          var rsBlocks = QRRSBlock.getRSBlocks(typeNumber, _errorCorrectionLevel);
          var buffer = qrBitBuffer();

          for (var i = 0; i < _dataList.length; i++) {
            var data = _dataList[i];
            buffer.put(data.getMode(), 4);
            buffer.put(data.getLength(), QRUtil.getLengthInBits(data.getMode(), typeNumber) );
            data.write(buffer);
          }

          var totalDataCount = 0;
          for (var i = 0; i < rsBlocks.length; i++) {
            totalDataCount += rsBlocks[i].dataCount;
          }

          if (buffer.getLengthInBits() <= totalDataCount * 8) {
            break;
          }
        }

        _typeNumber = typeNumber;
      }

      makeImpl(false, getBestMaskPattern() );
    };

    return _this;
  };

  //---------------------------------------------------------------------
  // qrcode.stringToBytes
  //---------------------------------------------------------------------

  qrcode.stringToBytesFuncs = {
    'default' : function(s) {
      var bytes = [];
      for (var i = 0; i < s.length; i += 1) {
        var c = s.charCodeAt(i);
        bytes.push(c & 0xff);
      }
      return bytes;
    }
  };

  qrcode.stringToBytes = qrcode.stringToBytesFuncs['default'];

  //---------------------------------------------------------------------
  // QRMode
  //---------------------------------------------------------------------

  var QRMode = {
    MODE_NUMBER :    1 << 0,
    MODE_ALPHA_NUM : 1 << 1,
    MODE_8BIT_BYTE : 1 << 2,
    MODE_KANJI :     1 << 3
  };

  //---------------------------------------------------------------------
  // QRErrorCorrectionLevel
  //---------------------------------------------------------------------

  var QRErrorCorrectionLevel = {
    L : 1,
    M : 0,
    Q : 3,
    H : 2
  };

  //---------------------------------------------------------------------
  // QRMaskPattern
  //---------------------------------------------------------------------

  var QRMaskPattern = {
    PATTERN000 : 0,
    PATTERN001 : 1,
    PATTERN010 : 2,
    PATTERN011 : 3,
    PATTERN100 : 4,
    PATTERN101 : 5,
    PATTERN110 : 6,
    PATTERN111 : 7
  };

  //---------------------------------------------------------------------
  // QRUtil
  //---------------------------------------------------------------------

  var QRUtil = function() {

    var PATTERN_POSITION_TABLE = [
      [],
      [6, 18],
      [6, 22],
      [6, 26],
      [6, 30],
      [6, 34],
      [6, 22, 38],
      [6, 24, 42],
      [6, 26, 46],
      [6, 28, 50],
      [6, 30, 54],
      [6, 32, 58],
      [6, 34, 62],
      [6, 26, 46, 66],
      [6, 26, 48, 70],
      [6, 26, 50, 74],
      [6, 30, 54, 78],
      [6, 30, 56, 82],
      [6, 30, 58, 86],
      [6, 34, 62, 90],
      [6, 28, 50, 72, 94],
      [6, 26, 50, 74, 98],
      [6, 30, 54, 78, 102],
      [6, 28, 54, 80, 106],
      [6, 32, 58, 84, 110],
      [6, 30, 58, 86, 114],
      [6, 34, 62, 90, 118],
      [6, 26, 50, 74, 98, 122],
      [6, 30, 54, 78, 102, 126],
      [6, 26, 52, 78, 104, 130],
      [6, 30, 56, 82, 108, 134],
      [6, 34, 60, 86, 112, 138],
      [6, 30, 58, 86, 114, 142],
      [6, 34, 62, 90, 118, 146],
      [6, 30, 54, 78, 102, 126, 150],
      [6, 24, 50, 76, 102, 128, 154],
      [6, 28, 54, 80, 106, 132, 158],
      [6, 32, 58, 84, 110, 136, 162],
      [6, 26, 54, 82, 110, 138, 166],
      [6, 30, 58, 86, 114, 142, 170]
    ];
    var G15 = (1 << 10) | (1 << 8) | (1 << 5) | (1 << 4) | (1 << 2) | (1 << 1) | (1 << 0);
    var G18 = (1 << 12) | (1 << 11) | (1 << 10) | (1 << 9) | (1 << 8) | (1 << 5) | (1 << 2) | (1 << 0);
    var G15_MASK = (1 << 14) | (1 << 12) | (1 << 10) | (1 << 4) | (1 << 1);

    var _this = {};

    var getBCHDigit = function(data) {
      var digit = 0;
      while (data != 0) {
        digit += 1;
        data >>>= 1;
      }
      return digit;
    };

    _this.getBCHTypeInfo = function(data) {
      var d = data << 10;
      while (getBCHDigit(d) - getBCHDigit(G15) >= 0) {
        d ^= (G15 << (getBCHDigit(d) - getBCHDigit(G15) ) );
      }
      return ( (data << 10) | d) ^ G15_MASK;
    };

    _this.getBCHTypeNumber = function(data) {
      var d = data << 12;
      while (getBCHDigit(d) - getBCHDigit(G18) >= 0) {
        d ^= (G18 << (getBCHDigit(d) - getBCHDigit(G18) ) );
      }
      return (data << 12) | d;
    };

    _this.getPatternPosition = function(typeNumber) {
      return PATTERN_POSITION_TABLE[typeNumber - 1];
    };

    _this.getMaskFunction = function(maskPattern) {

      switch (maskPattern) {

      case QRMaskPattern.PATTERN000 :
        return function(i, j) { return (i + j) % 2 == 0; };
      case QRMaskPattern.PATTERN001 :
        return function(i, j) { return i % 2 == 0; };
      case QRMaskPattern.PATTERN010 :
        return function(i, j) { return j % 3 == 0; };
      case QRMaskPattern.PATTERN011 :
        return function(i, j) { return (i + j) % 3 == 0; };
      case QRMaskPattern.PATTERN100 :
        return function(i, j) { return (Math.floor(i / 2) + Math.floor(j / 3) ) % 2 == 0; };
      case QRMaskPattern.PATTERN101 :
        return function(i, j) { return (i * j) % 2 + (i * j) % 3 == 0; };
      case QRMaskPattern.PATTERN110 :
        return function(i, j) { return ( (i * j) % 2 + (i * j) % 3) % 2 == 0; };
      case QRMaskPattern.PATTERN111 :
        return function(i, j) { return ( (i * j) % 3 + (i + j) % 2) % 2 == 0; };

      default :
        throw 'bad maskPattern:' + maskPattern;
      }
    };

    _this.getErrorCorrectPolynomial = function(errorCorrectLength) {
      var a = qrPolynomial([1], 0);
      for (var i = 0; i < errorCorrectLength; i += 1) {
        a = a.multiply(qrPolynomial([1, QRMath.gexp(i)], 0) );
      }
      return a;
    };

    _this.getLengthInBits = function(mode, type) {

      if (1 <= type && type < 10) {

        // 1 - 9

        switch(mode) {
        case QRMode.MODE_NUMBER    : return 10;
        case QRMode.MODE_ALPHA_NUM : return 9;
        case QRMode.MODE_8BIT_BYTE : return 8;
        case QRMode.MODE_KANJI     : return 8;
        default :
          throw 'mode:' + mode;
        }

      } else if (type < 27) {

        // 10 - 26

        switch(mode) {
        case QRMode.MODE_NUMBER    : return 12;
        case QRMode.MODE_ALPHA_NUM : return 11;
        case QRMode.MODE_8BIT_BYTE : return 16;
        case QRMode.MODE_KANJI     : return 10;
        default :
          throw 'mode:' + mode;
        }

      } else if (type < 41) {

        // 27 - 40

        switch(mode) {
        case QRMode.MODE_NUMBER    : return 14;
        case QRMode.MODE_ALPHA_NUM : return 13;
        case QRMode.MODE_8BIT_BYTE : return 16;
        case QRMode.MODE_KANJI     : return 12;
        default :
          throw 'mode:' + mode;
        }

      } else {
        throw 'type:' + type;
      }
    };

    _this.getLostPoint = function(qrcode) {

      var moduleCount = qrcode.getModuleCount();

      var lostPoint = 0;

      // LEVEL1

      for (var row = 0; row < moduleCount; row += 1) {
        for (var col = 0; col < moduleCount; col += 1) {

          var sameCount = 0;
          var dark = qrcode.isDark(row, col);

          for (var r = -1; r <= 1; r += 1) {

            if (row + r < 0 || moduleCount <= row + r) {
              continue;
            }

            for (var c = -1; c <= 1; c += 1) {

              if (col + c < 0 || moduleCount <= col + c) {
                continue;
              }

              if (r == 0 && c == 0) {
                continue;
              }

              if (dark == qrcode.isDark(row + r, col + c) ) {
                sameCount += 1;
              }
            }
          }

          if (sameCount > 5) {
            lostPoint += (3 + sameCount - 5);
          }
        }
      };

      // LEVEL2

      for (var row = 0; row < moduleCount - 1; row += 1) {
        for (var col = 0; col < moduleCount - 1; col += 1) {
          var count = 0;
          if (qrcode.isDark(row, col) ) count += 1;
          if (qrcode.isDark(row + 1, col) ) count += 1;
          if (qrcode.isDark(row, col + 1) ) count += 1;
          if (qrcode.isDark(row + 1, col + 1) ) count += 1;
          if (count == 0 || count == 4) {
            lostPoint += 3;
          }
        }
      }

      // LEVEL3

      for (var row = 0; row < moduleCount; row += 1) {
        for (var col = 0; col < moduleCount - 6; col += 1) {
          if (qrcode.isDark(row, col)
              && !qrcode.isDark(row, col + 1)
              &&  qrcode.isDark(row, col + 2)
              &&  qrcode.isDark(row, col + 3)
              &&  qrcode.isDark(row, col + 4)
              && !qrcode.isDark(row, col + 5)
              &&  qrcode.isDark(row, col + 6) ) {
            lostPoint += 40;
          }
        }
      }

      for (var col = 0; col < moduleCount; col += 1) {
        for (var row = 0; row < moduleCount - 6; row += 1) {
          if (qrcode.isDark(row, col)
              && !qrcode.isDark(row + 1, col)
              &&  qrcode.isDark(row + 2, col)
              &&  qrcode.isDark(row + 3, col)
              &&  qrcode.isDark(row + 4, col)
              && !qrcode.isDark(row + 5, col)
              &&  qrcode.isDark(row + 6, col) ) {
            lostPoint += 40;
          }
        }
      }

      // LEVEL4

      var darkCount = 0;

      for (var col = 0; col < moduleCount; col += 1) {
        for (var row = 0; row < moduleCount; row += 1) {
          if (qrcode.isDark(row, col) ) {
            darkCount += 1;
          }
        }
      }

      var ratio = Math.abs(100 * darkCount / moduleCount / moduleCount - 50) / 5;
      lostPoint += ratio * 10;

      return lostPoint;
    };

    return _this;
  }();

  //---------------------------------------------------------------------
  // QRMath
  //---------------------------------------------------------------------

  var QRMath = function() {

    var EXP_TABLE = new Array(256);
    var LOG_TABLE = new Array(256);

    // initialize tables
    for (var i = 0; i < 8; i += 1) {
      EXP_TABLE[i] = 1 << i;
    }
    for (var i = 8; i < 256; i += 1) {
      EXP_TABLE[i] = EXP_TABLE[i - 4]
        ^ EXP_TABLE[i - 5]
        ^ EXP_TABLE[i - 6]
        ^ EXP_TABLE[i - 8];
    }
    for (var i = 0; i < 255; i += 1) {
      LOG_TABLE[EXP_TABLE[i] ] = i;
    }

    var _this = {};

    _this.glog = function(n) {

      if (n < 1) {
        throw 'glog(' + n + ')';
      }

      return LOG_TABLE[n];
    };

    _this.gexp = function(n) {

      while (n < 0) {
        n += 255;
      }

      while (n >= 256) {
        n -= 255;
      }

      return EXP_TABLE[n];
    };

    return _this;
  }();

  //---------------------------------------------------------------------
  // qrPolynomial
  //---------------------------------------------------------------------

  function qrPolynomial(num, shift) {

    if (typeof num.length == 'undefined') {
      throw num.length + '/' + shift;
    }

    var _num = function() {
      var offset = 0;
      while (offset < num.length && num[offset] == 0) {
        offset += 1;
      }
      var _num = new Array(num.length - offset + shift);
      for (var i = 0; i < num.length - offset; i += 1) {
        _num[i] = num[i + offset];
      }
      return _num;
    }();

    var _this = {};

    _this.getAt = function(index) {
      return _num[index];
    };

    _this.getLength = function() {
      return _num.length;
    };

    _this.multiply = function(e) {

      var num = new Array(_this.getLength() + e.getLength() - 1);

      for (var i = 0; i < _this.getLength(); i += 1) {
        for (var j = 0; j < e.getLength(); j += 1) {
          num[i + j] ^= QRMath.gexp(QRMath.glog(_this.getAt(i) ) + QRMath.glog(e.getAt(j) ) );
        }
      }

      return qrPolynomial(num, 0);
    };

    _this.mod = function(e) {

      if (_this.getLength() - e.getLength() < 0) {
        return _this;
      }

      var ratio = QRMath.glog(_this.getAt(0) ) - QRMath.glog(e.getAt(0) );

      var num = new Array(_this.getLength() );
      for (var i = 0; i < _this.getLength(); i += 1) {
        num[i] = _this.getAt(i);
      }

      for (var i = 0; i < e.getLength(); i += 1) {
        num[i] ^= QRMath.gexp(QRMath.glog(e.getAt(i) ) + ratio);
      }

      // recursive call
      return qrPolynomial(num, 0).mod(e);
    };

    return _this;
  };

  //---------------------------------------------------------------------
  // QRRSBlock
  //---------------------------------------------------------------------

  var QRRSBlock = function() {

    var RS_BLOCK_TABLE = [

      // L
      // M
      // Q
      // H

      // 1
      [1, 26, 19],
      [1, 26, 16],
      [1, 26, 13],
      [1, 26, 9],

      // 2
      [1, 44, 34],
      [1, 44, 28],
      [1, 44, 22],
      [1, 44, 16],

      // 3
      [1, 70, 55],
      [1, 70, 44],
      [2, 35, 17],
      [2, 35, 13],

      // 4
      [1, 100, 80],
      [2, 50, 32],
      [2, 50, 24],
      [4, 25, 9],

      // 5
      [1, 134, 108],
      [2, 67, 43],
      [2, 33, 15, 2, 34, 16],
      [2, 33, 11, 2, 34, 12],

      // 6
      [2, 86, 68],
      [4, 43, 27],
      [4, 43, 19],
      [4, 43, 15],

      // 7
      [2, 98, 78],
      [4, 49, 31],
      [2, 32, 14, 4, 33, 15],
      [4, 39, 13, 1, 40, 14],

      // 8
      [2, 121, 97],
      [2, 60, 38, 2, 61, 39],
      [4, 40, 18, 2, 41, 19],
      [4, 40, 14, 2, 41, 15],

      // 9
      [2, 146, 116],
      [3, 58, 36, 2, 59, 37],
      [4, 36, 16, 4, 37, 17],
      [4, 36, 12, 4, 37, 13],

      // 10
      [2, 86, 68, 2, 87, 69],
      [4, 69, 43, 1, 70, 44],
      [6, 43, 19, 2, 44, 20],
      [6, 43, 15, 2, 44, 16],

      // 11
      [4, 101, 81],
      [1, 80, 50, 4, 81, 51],
      [4, 50, 22, 4, 51, 23],
      [3, 36, 12, 8, 37, 13],

      // 12
      [2, 116, 92, 2, 117, 93],
      [6, 58, 36, 2, 59, 37],
      [4, 46, 20, 6, 47, 21],
      [7, 42, 14, 4, 43, 15],

      // 13
      [4, 133, 107],
      [8, 59, 37, 1, 60, 38],
      [8, 44, 20, 4, 45, 21],
      [12, 33, 11, 4, 34, 12],

      // 14
      [3, 145, 115, 1, 146, 116],
      [4, 64, 40, 5, 65, 41],
      [11, 36, 16, 5, 37, 17],
      [11, 36, 12, 5, 37, 13],

      // 15
      [5, 109, 87, 1, 110, 88],
      [5, 65, 41, 5, 66, 42],
      [5, 54, 24, 7, 55, 25],
      [11, 36, 12, 7, 37, 13],

      // 16
      [5, 122, 98, 1, 123, 99],
      [7, 73, 45, 3, 74, 46],
      [15, 43, 19, 2, 44, 20],
      [3, 45, 15, 13, 46, 16],

      // 17
      [1, 135, 107, 5, 136, 108],
      [10, 74, 46, 1, 75, 47],
      [1, 50, 22, 15, 51, 23],
      [2, 42, 14, 17, 43, 15],

      // 18
      [5, 150, 120, 1, 151, 121],
      [9, 69, 43, 4, 70, 44],
      [17, 50, 22, 1, 51, 23],
      [2, 42, 14, 19, 43, 15],

      // 19
      [3, 141, 113, 4, 142, 114],
      [3, 70, 44, 11, 71, 45],
      [17, 47, 21, 4, 48, 22],
      [9, 39, 13, 16, 40, 14],

      // 20
      [3, 135, 107, 5, 136, 108],
      [3, 67, 41, 13, 68, 42],
      [15, 54, 24, 5, 55, 25],
      [15, 43, 15, 10, 44, 16],

      // 21
      [4, 144, 116, 4, 145, 117],
      [17, 68, 42],
      [17, 50, 22, 6, 51, 23],
      [19, 46, 16, 6, 47, 17],

      // 22
      [2, 139, 111, 7, 140, 112],
      [17, 74, 46],
      [7, 54, 24, 16, 55, 25],
      [34, 37, 13],

      // 23
      [4, 151, 121, 5, 152, 122],
      [4, 75, 47, 14, 76, 48],
      [11, 54, 24, 14, 55, 25],
      [16, 45, 15, 14, 46, 16],

      // 24
      [6, 147, 117, 4, 148, 118],
      [6, 73, 45, 14, 74, 46],
      [11, 54, 24, 16, 55, 25],
      [30, 46, 16, 2, 47, 17],

      // 25
      [8, 132, 106, 4, 133, 107],
      [8, 75, 47, 13, 76, 48],
      [7, 54, 24, 22, 55, 25],
      [22, 45, 15, 13, 46, 16],

      // 26
      [10, 142, 114, 2, 143, 115],
      [19, 74, 46, 4, 75, 47],
      [28, 50, 22, 6, 51, 23],
      [33, 46, 16, 4, 47, 17],

      // 27
      [8, 152, 122, 4, 153, 123],
      [22, 73, 45, 3, 74, 46],
      [8, 53, 23, 26, 54, 24],
      [12, 45, 15, 28, 46, 16],

      // 28
      [3, 147, 117, 10, 148, 118],
      [3, 73, 45, 23, 74, 46],
      [4, 54, 24, 31, 55, 25],
      [11, 45, 15, 31, 46, 16],

      // 29
      [7, 146, 116, 7, 147, 117],
      [21, 73, 45, 7, 74, 46],
      [1, 53, 23, 37, 54, 24],
      [19, 45, 15, 26, 46, 16],

      // 30
      [5, 145, 115, 10, 146, 116],
      [19, 75, 47, 10, 76, 48],
      [15, 54, 24, 25, 55, 25],
      [23, 45, 15, 25, 46, 16],

      // 31
      [13, 145, 115, 3, 146, 116],
      [2, 74, 46, 29, 75, 47],
      [42, 54, 24, 1, 55, 25],
      [23, 45, 15, 28, 46, 16],

      // 32
      [17, 145, 115],
      [10, 74, 46, 23, 75, 47],
      [10, 54, 24, 35, 55, 25],
      [19, 45, 15, 35, 46, 16],

      // 33
      [17, 145, 115, 1, 146, 116],
      [14, 74, 46, 21, 75, 47],
      [29, 54, 24, 19, 55, 25],
      [11, 45, 15, 46, 46, 16],

      // 34
      [13, 145, 115, 6, 146, 116],
      [14, 74, 46, 23, 75, 47],
      [44, 54, 24, 7, 55, 25],
      [59, 46, 16, 1, 47, 17],

      // 35
      [12, 151, 121, 7, 152, 122],
      [12, 75, 47, 26, 76, 48],
      [39, 54, 24, 14, 55, 25],
      [22, 45, 15, 41, 46, 16],

      // 36
      [6, 151, 121, 14, 152, 122],
      [6, 75, 47, 34, 76, 48],
      [46, 54, 24, 10, 55, 25],
      [2, 45, 15, 64, 46, 16],

      // 37
      [17, 152, 122, 4, 153, 123],
      [29, 74, 46, 14, 75, 47],
      [49, 54, 24, 10, 55, 25],
      [24, 45, 15, 46, 46, 16],

      // 38
      [4, 152, 122, 18, 153, 123],
      [13, 74, 46, 32, 75, 47],
      [48, 54, 24, 14, 55, 25],
      [42, 45, 15, 32, 46, 16],

      // 39
      [20, 147, 117, 4, 148, 118],
      [40, 75, 47, 7, 76, 48],
      [43, 54, 24, 22, 55, 25],
      [10, 45, 15, 67, 46, 16],

      // 40
      [19, 148, 118, 6, 149, 119],
      [18, 75, 47, 31, 76, 48],
      [34, 54, 24, 34, 55, 25],
      [20, 45, 15, 61, 46, 16]
    ];

    var qrRSBlock = function(totalCount, dataCount) {
      var _this = {};
      _this.totalCount = totalCount;
      _this.dataCount = dataCount;
      return _this;
    };

    var _this = {};

    var getRsBlockTable = function(typeNumber, errorCorrectionLevel) {

      switch(errorCorrectionLevel) {
      case QRErrorCorrectionLevel.L :
        return RS_BLOCK_TABLE[(typeNumber - 1) * 4 + 0];
      case QRErrorCorrectionLevel.M :
        return RS_BLOCK_TABLE[(typeNumber - 1) * 4 + 1];
      case QRErrorCorrectionLevel.Q :
        return RS_BLOCK_TABLE[(typeNumber - 1) * 4 + 2];
      case QRErrorCorrectionLevel.H :
        return RS_BLOCK_TABLE[(typeNumber - 1) * 4 + 3];
      default :
        return undefined;
      }
    };

    _this.getRSBlocks = function(typeNumber, errorCorrectionLevel) {

      var rsBlock = getRsBlockTable(typeNumber, errorCorrectionLevel);

      if (typeof rsBlock == 'undefined') {
        throw 'bad rs block @ typeNumber:' + typeNumber +
            '/errorCorrectionLevel:' + errorCorrectionLevel;
      }

      var length = rsBlock.length / 3;

      var list = [];

      for (var i = 0; i < length; i += 1) {

        var count = rsBlock[i * 3 + 0];
        var totalCount = rsBlock[i * 3 + 1];
        var dataCount = rsBlock[i * 3 + 2];

        for (var j = 0; j < count; j += 1) {
          list.push(qrRSBlock(totalCount, dataCount) );
        }
      }

      return list;
    };

    return _this;
  }();

  //---------------------------------------------------------------------
  // qrBitBuffer
  //---------------------------------------------------------------------

  var qrBitBuffer = function() {

    var _buffer = [];
    var _length = 0;

    var _this = {};

    _this.getBuffer = function() {
      return _buffer;
    };

    _this.getAt = function(index) {
      var bufIndex = Math.floor(index / 8);
      return ( (_buffer[bufIndex] >>> (7 - index % 8) ) & 1) == 1;
    };

    _this.put = function(num, length) {
      for (var i = 0; i < length; i += 1) {
        _this.putBit( ( (num >>> (length - i - 1) ) & 1) == 1);
      }
    };

    _this.getLengthInBits = function() {
      return _length;
    };

    _this.putBit = function(bit) {

      var bufIndex = Math.floor(_length / 8);
      if (_buffer.length <= bufIndex) {
        _buffer.push(0);
      }

      if (bit) {
        _buffer[bufIndex] |= (0x80 >>> (_length % 8) );
      }

      _length += 1;
    };

    return _this;
  };

  //---------------------------------------------------------------------
  // qrNumber
  //---------------------------------------------------------------------

  var qrNumber = function(data) {

    var _mode = QRMode.MODE_NUMBER;
    var _data = data;

    var _this = {};

    _this.getMode = function() {
      return _mode;
    };

    _this.getLength = function(buffer) {
      return _data.length;
    };

    _this.write = function(buffer) {

      var data = _data;

      var i = 0;

      while (i + 2 < data.length) {
        buffer.put(strToNum(data.substring(i, i + 3) ), 10);
        i += 3;
      }

      if (i < data.length) {
        if (data.length - i == 1) {
          buffer.put(strToNum(data.substring(i, i + 1) ), 4);
        } else if (data.length - i == 2) {
          buffer.put(strToNum(data.substring(i, i + 2) ), 7);
        }
      }
    };

    var strToNum = function(s) {
      var num = 0;
      for (var i = 0; i < s.length; i += 1) {
        num = num * 10 + chatToNum(s.charAt(i) );
      }
      return num;
    };

    var chatToNum = function(c) {
      if ('0' <= c && c <= '9') {
        return c.charCodeAt(0) - '0'.charCodeAt(0);
      }
      throw 'illegal char :' + c;
    };

    return _this;
  };

  //---------------------------------------------------------------------
  // qrAlphaNum
  //---------------------------------------------------------------------

  var qrAlphaNum = function(data) {

    var _mode = QRMode.MODE_ALPHA_NUM;
    var _data = data;

    var _this = {};

    _this.getMode = function() {
      return _mode;
    };

    _this.getLength = function(buffer) {
      return _data.length;
    };

    _this.write = function(buffer) {

      var s = _data;

      var i = 0;

      while (i + 1 < s.length) {
        buffer.put(
          getCode(s.charAt(i) ) * 45 +
          getCode(s.charAt(i + 1) ), 11);
        i += 2;
      }

      if (i < s.length) {
        buffer.put(getCode(s.charAt(i) ), 6);
      }
    };

    var getCode = function(c) {

      if ('0' <= c && c <= '9') {
        return c.charCodeAt(0) - '0'.charCodeAt(0);
      } else if ('A' <= c && c <= 'Z') {
        return c.charCodeAt(0) - 'A'.charCodeAt(0) + 10;
      } else {
        switch (c) {
        case ' ' : return 36;
        case '$' : return 37;
        case '%' : return 38;
        case '*' : return 39;
        case '+' : return 40;
        case '-' : return 41;
        case '.' : return 42;
        case '/' : return 43;
        case ':' : return 44;
        default :
          throw 'illegal char :' + c;
        }
      }
    };

    return _this;
  };

  //---------------------------------------------------------------------
  // qr8BitByte
  //---------------------------------------------------------------------

  var qr8BitByte = function(data) {

    var _mode = QRMode.MODE_8BIT_BYTE;
    var _data = data;
    var _bytes = qrcode.stringToBytes(data);

    var _this = {};

    _this.getMode = function() {
      return _mode;
    };

    _this.getLength = function(buffer) {
      return _bytes.length;
    };

    _this.write = function(buffer) {
      for (var i = 0; i < _bytes.length; i += 1) {
        buffer.put(_bytes[i], 8);
      }
    };

    return _this;
  };

  //---------------------------------------------------------------------
  // qrKanji
  //---------------------------------------------------------------------

  var qrKanji = function(data) {

    var _mode = QRMode.MODE_KANJI;
    var _data = data;

    var stringToBytes = qrcode.stringToBytesFuncs['SJIS'];
    if (!stringToBytes) {
      throw 'sjis not supported.';
    }
    !function(c, code) {
      // self test for sjis support.
      var test = stringToBytes(c);
      if (test.length != 2 || ( (test[0] << 8) | test[1]) != code) {
        throw 'sjis not supported.';
      }
    }('\u53cb', 0x9746);

    var _bytes = stringToBytes(data);

    var _this = {};

    _this.getMode = function() {
      return _mode;
    };

    _this.getLength = function(buffer) {
      return ~~(_bytes.length / 2);
    };

    _this.write = function(buffer) {

      var data = _bytes;

      var i = 0;

      while (i + 1 < data.length) {

        var c = ( (0xff & data[i]) << 8) | (0xff & data[i + 1]);

        if (0x8140 <= c && c <= 0x9FFC) {
          c -= 0x8140;
        } else if (0xE040 <= c && c <= 0xEBBF) {
          c -= 0xC140;
        } else {
          throw 'illegal char at ' + (i + 1) + '/' + c;
        }

        c = ( (c >>> 8) & 0xff) * 0xC0 + (c & 0xff);

        buffer.put(c, 13);

        i += 2;
      }

      if (i < data.length) {
        throw 'illegal char at ' + (i + 1);
      }
    };

    return _this;
  };

  //---------------------------------------------------------------------
  // returns qrcode function.

  return qrcode;
}();
</script>
<div class="layout">
<div class="sb-overlay" id="sb-overlay"></div>
<aside class="sidebar" id="sidebar">
<div class="sb-brand"><img class="sb-logo" src="/logo.png" alt="" aria-hidden="true"><h1 data-i18n="app.title">RustDesk 服务控制台</h1></div>
<nav aria-label="主导航" data-i18n-aria="nav.label">
<button data-s="overview" class="active" title="概览" data-i18n-title="nav.overview"><span class="nav-ic" aria-hidden="true"><svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect x="2" y="2" width="5" height="5" rx="1"/><rect x="9" y="2" width="5" height="5" rx="1"/><rect x="2" y="9" width="5" height="5" rx="1"/><rect x="9" y="9" width="5" height="5" rx="1"/></svg></span><span class="nav-label" data-i18n="nav.overview">概览</span></button>
<div class="nav-group-label" data-i18n="nav.g_devices">设备与审计</div>
<button data-s="devices" title="设备" data-i18n-title="nav.devices"><span class="nav-ic" aria-hidden="true"><svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect x="2" y="2" width="12" height="9" rx="1"/><path d="M6 14h4M8 11v3"/></svg></span><span class="nav-label" data-i18n="nav.devices">设备</span></button>
<button data-s="audit" title="审计日志" data-i18n-title="nav.audit"><span class="nav-ic" aria-hidden="true"><svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect x="3.5" y="2" width="9" height="12" rx="1"/><path d="M6 5.5h4M6 8.5h4M6 11.5h2.5"/></svg></span><span class="nav-label" data-i18n="nav.audit">审计日志</span></button>
<div class="nav-group-label" data-i18n="nav.g_manage">管理与工具</div>
<button data-s="genclient" title="生成客户端" data-i18n-title="nav.genclient"><span class="nav-ic" aria-hidden="true"><svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M8 2v8.5M4.5 7.5 8 11l3.5-3.5M3 13.5h10"/></svg></span><span class="nav-label" data-i18n="nav.genclient">生成客户端</span></button>
<button data-s="users" class="adminonly" title="用户管理" data-i18n-title="nav.users"><span class="nav-ic" aria-hidden="true"><svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><circle cx="8" cy="5" r="2.6"/><path d="M2.8 14c.5-2.9 2.6-4.5 5.2-4.5S12.7 11.1 13.2 14"/></svg></span><span class="nav-label" data-i18n="nav.users">用户管理</span></button>
<button data-s="relays" class="adminonly" title="中继节点" data-i18n-title="nav.relays"><span class="nav-ic" aria-hidden="true"><svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><circle cx="8" cy="8" r="1.8"/><circle cx="8" cy="2.4" r="1.3"/><circle cx="13.2" cy="11.2" r="1.3"/><circle cx="2.8" cy="11.2" r="1.3"/><path d="M8 3.7v2.5M9.6 9.1l2.3 1.2M6.4 9.1l-2.3 1.2"/></svg></span><span class="nav-label" data-i18n="nav.relays">中继节点</span></button>
<button data-s="logs" title="日志管理" data-i18n-title="nav.logs"><span class="nav-ic" aria-hidden="true"><svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M4 2.5v11M7.5 2.5v11M11 2.5v11M13.8 5.5 11 4.8M2.2 10.5 5 11.2"/></svg></span><span class="nav-label" data-i18n="nav.logs">日志管理</span></button>
<button data-s="settings" class="adminonly" title="服务器设置" data-i18n-title="nav.settings"><span class="nav-ic" aria-hidden="true"><svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><circle cx="8" cy="8" r="2.5"/><path d="M8 2v2M8 12v2M2 8h2M12 8h2M4.2 4.2l1.4 1.4M10.4 10.4l1.4 1.4M11.8 4.2l-1.4 1.4M5.6 10.4l-1.4 1.4"/></svg></span><span class="nav-label" data-i18n="nav.settings">服务器设置</span></button>
<button data-s="tokens" title="API key" data-i18n-title="nav.tokens"><span class="nav-ic" aria-hidden="true"><svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><circle cx="5.5" cy="8" r="3"/><path d="M8.5 8H14M11.5 8v2.5M14 8v1.8"/></svg></span><span class="nav-label" data-i18n="nav.tokens">API key</span></button>
</nav>
<button type="button" class="sb-collapse" id="sb-collapse" aria-label="收起侧边栏" aria-expanded="true">«</button>
</aside>
<div class="main">
<div class="wrap">
<div class="topbar">
<button class="ghost" id="menu-btn" aria-label="菜单"><svg viewBox="0 0 16 16" width="16" height="16" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"><path d="M2 4h12M2 8h12M2 12h12"/></svg></button>
<img class="topbar-logo" src="/logo.png" alt="" aria-hidden="true"><span class="topbar-title" id="topbar-title">概览</span>
<div class="search-wrap"><span class="search-ic" aria-hidden="true"><svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"><circle cx="7" cy="7" r="4.6"/><path d="M10.6 10.6 14 14"/></svg></span><input type="search" id="top-search" data-i18n-ph="search.ph" data-i18n-aria="search.ph" placeholder="搜索设备 / 用户 / IP" autocomplete="off" role="combobox" aria-expanded="false" aria-controls="search-results" aria-autocomplete="list"><div class="search-results" id="search-results" role="listbox" hidden></div></div><button type="button" class="ghost iconbtn" id="theme-btn"></button><button type="button" class="ghost iconbtn" id="lang-btn"><svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round"><circle cx="8" cy="8" r="6.2"/><path d="M1.8 8h12.4"/><path d="M8 1.8c1.7 1.8 2.5 3.9 2.5 6.2s-.8 4.4-2.5 6.2c-1.7-1.8-2.5-3.9-2.5-6.2S6.3 3.6 8 1.8z"/></svg></button><div class="user-menu-wrap"><button type="button" class="user-chip" id="user-menu-btn" aria-haspopup="true" aria-expanded="false"><span id="who-av"></span><span id="who" class="muted"></span><svg class="caret" viewBox="0 0 16 16" width="12" height="12" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M4 6l4 4 4-4"/></svg></button><div class="user-menu" id="user-menu" hidden><div class="um-head"><span id="um-av"></span><div><div class="um-name" id="um-name"></div><div class="um-sub" id="um-sub"></div></div></div><button type="button" id="avamenu"><svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="8" cy="5.4" r="2.6"/><path d="M3 13.4c.6-2.6 2.6-4 5-4s4.4 1.4 5 4"/></svg><span data-i18n="av.title">修改头像</span></button><button type="button" id="pwdchg"><svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="5.5" cy="8" r="3"/><path d="M8.5 8H14M11.5 8v2.5M14 8v1.8"/></svg><span data-i18n="pwd.title">修改密码</span></button><button type="button" id="mfachg"><svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M8 1.8 13 4v4c0 3.2-2.1 5.2-5 6.2C5.1 13.2 3 11.2 3 8V4z"/><path d="m5.8 8 1.6 1.6 2.8-3"/></svg><span data-i18n="mfa.title">多因素认证</span></button><button type="button" id="logout" class="danger"><svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M6 2.5H4.2A1.7 1.7 0 0 0 2.5 4.2v7.6A1.7 1.7 0 0 0 4.2 13.5H6"/><path d="M9.8 5.2 13 8l-3.2 2.8M12.8 8H6.5"/></svg><span data-i18n="app.logout">退出登录</span></button></div></div>
</div>
<div id="toast" role="status"></div>
<dialog id="av-dialog" style="border:1px solid var(--border);border-radius:14px;background:var(--surface);color:var(--text);max-width:420px;width:92vw;padding:20px">
<h2 data-i18n="av.title" style="margin-top:0">修改头像</h2>
<div class="av-grid" id="av-grid"></div>
<label data-i18n="av.upload">上传图片</label><input type="file" id="av-file" accept="image/*">
<div class="err" id="av-err"></div>
<p style="display:flex;gap:8px;justify-content:flex-end;margin:12px 0 0"><button class="ghost" id="av-close" data-i18n="app.close">关闭</button></p>
</dialog>
<dialog id="confirm-dialog" style="border:1px solid var(--border);border-radius:14px;background:var(--surface);color:var(--text);max-width:420px;width:92vw;padding:20px">
<h2 id="confirm-title" style="margin-top:0" data-i18n="app.confirm">请确认</h2>
<p id="confirm-msg" style="margin:0"></p>
<p style="display:flex;gap:8px;justify-content:flex-end;margin:16px 0 0"><button class="ghost" id="confirm-cancel" data-i18n="app.cancel">取消</button><button id="confirm-ok" class="danger" type="button">确定</button></p>
</dialog>
<dialog id="pwd-dialog" style="border:1px solid var(--border);border-radius:14px;background:var(--surface);color:var(--text);max-width:420px;width:92vw;padding:20px">
<h2 style="margin-top:0" data-i18n="usr.reset_pwd">重置密码</h2>
<p id="pwd-dialog-msg" style="margin:0"></p>
<label data-i18n="pwd.new">新密码</label><input id="pwd-dialog-input" type="password" autocomplete="new-password" placeholder="密码（至少 6 位）" data-i18n-ph="usr.new_pass_ph">
<div class="err" id="pwd-dialog-err"></div>
<p style="display:flex;gap:8px;justify-content:flex-end;margin:12px 0 0"><button class="ghost" id="pwd-dialog-cancel" data-i18n="app.cancel">取消</button><button id="pwd-dialog-ok" data-i18n="usr.reset_pwd">重置密码</button></p>
</dialog>
<dialog id="dev-owner-dialog" aria-labelledby="dev-owner-title" style="border:1px solid var(--border);border-radius:14px;background:var(--surface);color:var(--text);max-width:420px;width:92vw;padding:20px">
<h2 id="dev-owner-title" style="margin-top:0" data-i18n="dev.owner_title">修改所属用户</h2>
<p class="muted" id="dev-owner-device" style="margin:0"></p>
<form id="dev-owner-form" method="post">
<label for="dev-owner-select" data-i18n="dev.owner">所属用户</label>
<select id="dev-owner-select" name="username"></select>
<div class="err" id="dev-owner-err"></div>
<p style="display:flex;gap:8px;justify-content:flex-end;margin:12px 0 0"><button type="button" class="ghost" id="dev-owner-cancel" data-i18n="app.cancel">取消</button><button type="submit" id="dev-owner-save" data-i18n="dev.save">保存</button></p>
</form>
</dialog>
<div class="card" id="pwd-card" style="display:none"><h2 data-i18n="pwd.title">修改密码</h2>
<div class="err" id="pwd-err"></div><div class="ok" id="pwd-ok"></div>
<label data-i18n="pwd.old">旧密码</label><input id="pwd-old" type="password" placeholder="当前使用的密码" data-i18n-ph="pwd.old_ph">
<label data-i18n="pwd.new">新密码</label><input id="pwd-new" type="password" placeholder="新密码（至少 6 位）" data-i18n-ph="pwd.new_ph">
<label data-i18n="pwd.confirm">确认新密码</label><input id="pwd-confirm" type="password" placeholder="再次输入新密码" data-i18n-ph="pwd.confirm_ph">
<button id="pwd-submit" data-i18n="pwd.submit">确认修改</button> <button class="ghost" id="pwd-cancel" data-i18n="app.cancel">取消</button></div>
<div class="card" id="mfa-card" style="display:none"><h2 data-i18n="mfa.title">多因素认证</h2>
<div class="err" id="mfa-err"></div><div class="ok" id="mfa-ok"></div>
<p class="muted" id="mfa-status"></p>
<div id="mfa-setup" style="display:none"><p class="muted" data-i18n="mfa.scan">用验证器 App 扫码，或手动输入密钥</p>
<canvas id="mfa-qr"></canvas>
<label data-i18n="mfa.secret">密钥</label><div class="dl"><input readonly id="mfa-secret"><button class="ghost" id="mfa-copy" data-i18n="app.copy">复制</button></div>
<label data-i18n="mfa.code">验证码</label><input id="mfa-enable-code" autocomplete="one-time-code" inputmode="numeric" placeholder="6 位验证码或恢复码" data-i18n-ph="mfa.code_ph">
<button id="mfa-enable" data-i18n="mfa.verify_enable">验证并开启</button></div>
<div id="mfa-manage" style="display:none">
<label data-i18n="auth.password">密码</label><input id="mfa-pwd" type="password" autocomplete="current-password">
<label data-i18n="mfa.code">验证码</label><input id="mfa-manage-code" autocomplete="one-time-code" placeholder="6 位验证码或恢复码" data-i18n-ph="mfa.code_ph">
<button id="mfa-regen" data-i18n="mfa.regen">重新生成恢复码</button> <button class="danger" id="mfa-disable" data-i18n="mfa.disable">关闭</button></div>
<div id="mfa-recovery" style="display:none"><p class="err" data-i18n="mfa.recovery_warn">恢复码只显示一次，请妥善保存。每个恢复码只能用一次。</p>
<pre id="mfa-codes" style="font-family:monospace;background:var(--inset);border:1px solid var(--border);border-radius:6px;padding:10px"></pre>
<button id="mfa-download" data-i18n="mfa.download">下载恢复码</button></div>
<p><button class="ghost" id="mfa-close" data-i18n="app.cancel">取消</button></p></div>
<section id="s-overview" class="active">
<div class="row adminonly">
<div class="card stat-card" id="stat-card-users" role="button" tabindex="0"><div class="stat-ic ic-green"><svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="8" cy="5.2" r="2.7"/><path d="M2.9 13.6c.6-2.8 2.7-4.3 5.1-4.3s4.5 1.5 5.1 4.3"/></svg></div><div class="muted" data-i18n="ov.users">注册用户</div><div class="stat" id="stat-users">-</div></div>
<div class="card stat-card" id="stat-card-devices" role="button" tabindex="0"><div class="stat-ic ic-blue"><svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="2" y="2.5" width="12" height="9" rx="1.2"/><path d="M6 13.8h4M8 11.5v2.3"/></svg></div><div class="muted" data-i18n="ov.devices">已绑定设备</div><div class="stat" id="stat-devices">-</div></div>
<div class="card stat-card" id="stat-card-peers" role="button" tabindex="0"><div class="stat-ic ic-orange"><svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="2.5" y="1.8" width="11" height="4.8" rx="1.2"/><rect x="2.5" y="9.4" width="11" height="4.8" rx="1.2"/><path d="M4.85 4.2h.1M4.85 11.8h.1"/></svg></div><div class="muted" data-i18n="ov.peers">已注册终端（hbbs）</div><div class="stat" id="stat-peers">-</div></div>
</div>
<div class="err" id="ov-err"></div>
<div class="card adminonly"><h2 data-i18n="link.title">链路诊断</h2><div id="link-body" data-i18n="app.loading">加载中…</div></div>
<div class="card"><h2 data-i18n="ov.about">说明</h2>
<p class="muted" data-i18n="ov.about_text">客户端在「设置 → 网络」填入本服务器地址，或直接使用「生成客户端」里预绑定配置的安装包，即可配合账号登录使用。设备在客户端登录账号后会通过心跳自动绑定到所属用户。</p>
</div>
</section>

<section id="s-devices">
<div class="card"><h2 data-i18n="dev.title">设备</h2>
<p class="muted"><button class="ghost" id="dev-refresh" data-i18n="dev.refresh">刷新</button> <span id="dev-updated"></span> <span class="dev-stale" id="dev-stale" data-i18n="dev.stale" hidden>数据可能过期</span> <button class="ghost" id="dev-details-toggle">详情</button></p>
<p><button class="ghost aud-tab active" data-devfilter="all" data-i18n="dev.filter_all">全部</button> <button class="ghost aud-tab" data-devfilter="online" data-i18n="dev.filter_online">在线</button> <button class="ghost aud-tab" data-devfilter="offline" data-i18n="dev.filter_offline">离线</button> <button class="ghost aud-tab" data-devfilter="unbound" data-i18n="dev.filter_unbound">未绑定</button></p>
<div id="dev-list" data-i18n="app.loading">加载中…</div></div>
</section>

<section id="s-relays">
<div class="card adminonly" id="relay-card"><h2 data-i18n="relay.title">中继节点</h2>
<p class="muted" data-i18n="relay.desc">中继节点由常驻代理（relay-agent）管理：代理注册后每 20 秒心跳上报状态，控制台下发的配置随心跳响应加密回传。注册只建立管理关系，不会自动把节点加入中继轮询列表；在节点详情页可手动加入或移除轮询。</p>
<div class="err" id="relay-err"></div>
<label data-i18n="relay.label">备注（可选）</label><input id="relay-label" placeholder="如：香港中继" data-i18n-ph="relay.label_ph">
<label data-i18n="relay.expires">有效期（小时，1–168）</label><input id="relay-hours" type="number" value="24" min="1" max="168">
<button id="relay-gen" data-i18n="relay.gen">生成注册链接</button>
<div id="relay-new" style="margin-top:12px"></div>
<div id="relay-list" style="margin-top:12px" data-i18n="app.loading">加载中…</div>
<h2 style="margin-top:20px" data-i18n="relay.links_title">待使用的注册链接</h2>
<div id="relay-links" data-i18n="app.loading">加载中…</div></div>
<div class="card" id="relay-detail-card" style="display:none"><div id="relay-detail"></div></div>
</section>

<section id="s-logs">
<div class="card adminonly"><h2 data-i18n="log.op_title">操作日志</h2>
<p><input id="log-user" placeholder="账号" data-i18n-ph="log.user_ph" style="width:160px"> <select id="log-action" style="width:150px"><option value="" data-i18n="log.all_actions">全部动作</option></select> <label for="log-from" data-i18n="aud.from">起始日期</label> <input id="log-from" type="date" lang="zh-CN" style="width:150px"> <label for="log-to" data-i18n="aud.to">结束日期</label> <input id="log-to" type="date" lang="zh-CN" style="width:150px"> <button id="log-search" data-i18n="aud.search">搜索</button> <button class="ghost" id="log-refresh" data-i18n="aud.refresh">刷新</button> <button class="danger" id="log-clear" data-i18n="log.clear">清空</button></p>
<div id="log-list" data-i18n="app.loading">加载中…</div>
<p id="log-pager" style="margin-top:12px"></p></div>
<div class="card"><h2 data-i18n="log.presence_title">设备日志</h2>
<p><input id="pres-q" placeholder="设备 ID / 用户名" data-i18n-ph="log.presence_ph" style="width:200px"> <button id="pres-search" data-i18n="aud.search">搜索</button> <button class="ghost" id="pres-refresh" data-i18n="aud.refresh">刷新</button></p>
<div id="pres-list" data-i18n="app.loading">加载中…</div>
<p id="pres-pager" style="margin-top:12px"></p></div>
<div class="card adminonly" id="locks-card"><h2 data-i18n="lock.title">被锁定 IP 与账号</h2>
<div id="locks-list" data-i18n="app.loading">加载中…</div></div>
<div class="card adminonly"><h2 data-i18n="log.srv_title">服务端日志</h2>
<p><button class="ghost" data-srvlog="hbbs">hbbs.log</button> <button class="ghost" data-srvlog="hbbr">hbbr.log</button> <select id="srvlog-lines" style="width:110px"><option value="100">100 行</option><option value="200" selected>200 行</option><option value="500">500 行</option><option value="1000">1000 行</option></select></p>
<pre class="logview" id="srvlog-view" data-i18n="log.srv_pick">选择要查看的日志文件</pre></div>
</section>

<section id="s-audit">
<div class="card"><h2 data-i18n="aud.title">审计日志</h2>
<p class="muted" data-i18n="aud.desc">被控端上报的审计记录：连接会话、文件传输与告警。用户名来自设备绑定，未绑定设备只显示 ID。</p>
<p><button class="ghost aud-tab active" data-atab="conn" data-i18n="aud.tab_conn">连接</button> <button class="ghost aud-tab" data-atab="file" data-i18n="aud.tab_file">文件传输</button> <button class="ghost aud-tab" data-atab="alarm" data-i18n="aud.tab_alarm">告警</button> <button class="ghost" id="aud-export" data-i18n="aud.export">导出 CSV</button></p>
<p><input id="aud-q" placeholder="搜索控制端/被控端 ID、用户名、主机名" data-i18n-ph="aud.search_ph" style="width:320px"> <button id="aud-search" data-i18n="aud.search">搜索</button>
<select id="aud-days" style="width:120px"><option value="1" data-i18n="aud.range_today">今天</option><option value="7" data-i18n="aud.range_7d">7 天</option><option value="30" selected data-i18n="aud.range_30d">30 天</option><option value="0" data-i18n="aud.range_all">全部</option></select>
<button class="ghost" id="aud-refresh" data-i18n="aud.refresh">刷新</button></p>
<p><label for="aud-from" data-i18n="aud.from">起始日期</label> <input id="aud-from" type="date" lang="zh-CN" style="width:150px"> <label for="aud-to" data-i18n="aud.to">结束日期</label> <input id="aud-to" type="date" lang="zh-CN" style="width:150px"></p>
<div id="aud-list" data-i18n="app.loading">加载中…</div>
<p id="aud-pager" style="margin-top:12px"></p>
<div id="aud-list-file" style="display:none"></div>
<p id="aud-pager-file" style="margin-top:12px;display:none"></p>
<div id="aud-list-alarm" style="display:none"></div>
<p id="aud-pager-alarm" style="margin-top:12px;display:none"></p></div>
</section>

<section id="s-users">
<div class="card"><h2 data-i18n="usr.title">用户管理</h2>
<p><button id="usr-new-toggle" data-i18n="usr.create">新建用户</button></p>
<div id="usr-new-form" style="display:none">
<div class="err" id="usr-new-err"></div><div class="ok" id="usr-new-ok"></div>
<label data-i18n="usr.username">用户名</label><input id="usr-new-name" placeholder="用户名（3-32 位字母、数字、_-.)" data-i18n-ph="usr.new_name_ph">
<label data-i18n="usr.password">密码</label><input id="usr-new-pass" type="password" placeholder="密码（至少 6 位）" data-i18n-ph="usr.new_pass_ph">
<button id="usr-new-btn" data-i18n="usr.create_submit">创建</button> <button class="ghost" id="usr-new-cancel" data-i18n="app.cancel">取消</button>
</div>
<div id="user-list" style="margin-top:12px" data-i18n="app.loading">加载中…</div></div>
</section>

<section id="s-tokens">
<div class="card"><h2 data-i18n="tok.title">API key（供第三方系统集成）</h2>
<p class="muted"><span data-i18n="tok.desc1">请求带</span> <code>Authorization: Bearer rdt_...</code> <span data-i18n="tok.desc2">即可调用管理接口。API key 只在创建时显示一次。</span></p>
<div class="err" id="tok-err"></div><div class="ok" id="tok-new"></div>
<button id="tok-create" data-i18n="tok.create">添加 API key</button>
<div id="tok-list" style="margin-top:12px" data-i18n="app.loading">加载中…</div></div>
</section>

<section id="s-genclient">
<div class="card"><h2 data-i18n="gen.title">生成预绑定客户端</h2>
<p class="muted" data-i18n="gen.desc">生成的安装包已内置本服务器地址与密钥（编码进文件名，界面不显示服务器与密钥设置）。把下载链接发给用户即可，用户安装后直接登录账号使用。</p>
<div class="err" id="gen-err"></div>
<label data-i18n="gen.label">备注（可选）</label><input id="gen-label" placeholder="如：公司办公电脑" data-i18n-ph="gen.label_ph">
<button id="gen-btn" data-i18n="gen.btn">生成 Windows 客户端</button>
<div id="gen-list" style="margin-top:12px" data-i18n="app.loading">加载中…</div></div>
<div class="card"><h2 data-i18n="cfg.title">官方客户端手动配置</h2>
<p class="muted" data-i18n="cfg.desc">已经装好官方 RustDesk 客户端的用户不用下载上面的安装包：在官方客户端「设置 → 网络」里填入下面四项，保存后即可登录本服务器的账号使用。下面显示的值与生成客户端内置的配置完全一致。</p>
<div id="cfg-body" data-i18n="app.loading">加载中…</div></div>
<div class="card"><h2 data-i18n="dl.title">其他平台下载</h2>
<p class="muted" data-i18n="dl.desc">其他平台请下载官方 RustDesk 客户端，安装后按上方「官方客户端手动配置」填写服务器地址与密钥，即可登录本服务器的账号使用。默认显示官方直链；勾选「镜像加速」后切换为经 GitHub 镜像下载的加速链接（iOS 为 App Store 直链，不受影响）。</p>
<label style="display:flex;gap:8px;align-items:center"><input type="checkbox" id="dl-mirror"> <span data-i18n="dl.mirror">镜像加速</span></label>
<div id="dl-body" data-i18n="app.loading">加载中…</div></div>
</section>

<section id="s-settings">
<div class="card"><div class="set-savebar" id="set-savebar"><span id="set-dirty" data-i18n="set.unsaved">有未保存更改</span><button id="set-save-top" data-i18n="set.save">保存设置</button></div>
<h2 data-i18n="set.title">服务器设置</h2>
<div class="err" id="set-err"></div><div class="ok" id="set-ok"></div>
<label data-i18n="set.host_label">服务器公网地址（域名或 IP，不要带端口，生成客户端必填）</label>
<input id="set-host" placeholder="如 rd.example.com 或 203.0.113.10" data-i18n-ph="set.host_ph">
<label data-i18n="set.api_label">API 地址覆盖（可空，默认 http://公网地址:21114）</label>
<input id="set-api" placeholder="可空" data-i18n-ph="set.api_ph">
<label data-i18n="set.mirror_label">GitHub 加速镜像前缀（可空，下载官方客户端模板时优先使用；内置多个公共镜像自动轮询，最后直连）</label>
<input id="set-mirror" placeholder="如 https://gh-proxy.com" data-i18n-ph="set.mirror_ph">
<label style="display:flex;gap:8px;align-items:center"><input type="checkbox" id="set-hide"> <span data-i18n="set.hide">在客户端隐藏服务器/密钥设置（通过心跳下发）</span></label>
<label style="display:flex;gap:8px;align-items:center"><input type="checkbox" id="set-allowreg"> <span data-i18n="set.allowreg">允许开放注册（任何人可自助注册账号）</span></label>
<p class="muted" data-i18n="set.allowreg_note">关闭后仅管理员可建号；公网部署建议关闭。</p>
<label style="display:flex;gap:8px;align-items:center"><input type="checkbox" id="set-allowrc"> <span data-i18n="set.allowrc">允许远程修改配置（通过心跳下发到所有客户端）</span></label>
<p class="muted" data-i18n="set.allowrc_note">开启后控制端可改被控端密码与配置，仅限自有设备开启。</p>
<label style="display:flex;gap:8px;align-items:center"><input type="checkbox" id="set-mustlogin"> <span data-i18n="set.mustlogin">必须登录（所有客户端必须登录后才能连接）</span></label>
<p class="muted" data-i18n="set.mustlogin_note">开启后未登录的客户端无法连接；纯 ID+Key 部署请勿开启。</p>
<label style="display:flex;gap:8px;align-items:center"><input type="checkbox" id="set-mfareq"> <span data-i18n="mfa.set_required">强制开启 MFA（所有用户须绑定验证器）</span></label>
<h2 style="margin-top:20px" data-i18n="lset.title">登录锁定</h2>
<label data-i18n="lset.strategy">锁定策略</label>
<select id="set-lock-strategy"><option value="ip_first" data-i18n="lset.ip_first">优先锁 IP（公网来源计 IP，内网来源计账号）</option><option value="both" data-i18n="lset.both">IP 与账号都计</option></select>
<label style="display:flex;gap:8px;align-items:center"><input type="checkbox" id="set-lock-ip-en"> <span data-i18n="lset.ip_en">启用 IP 锁定</span></label>
<label data-i18n="lset.ip_max">IP 失败次数上限</label><input id="set-lock-ip-max" type="number" min="1" max="100000">
<label data-i18n="lset.ip_secs">IP 锁定时长（秒）</label><input id="set-lock-ip-secs" type="number" min="60" max="43200">
<label style="display:flex;gap:8px;align-items:center"><input type="checkbox" id="set-lock-acct-en"> <span data-i18n="lset.acct_en">启用账号锁定</span></label>
<label data-i18n="lset.acct_max">账号失败次数上限</label><input id="set-lock-acct-max" type="number" min="1" max="1000">
<label data-i18n="lset.acct_secs">账号锁定基础时长（秒，连续触发翻倍）</label><input id="set-lock-acct-secs" type="number" min="60" max="43200">
<label data-i18n="lset.window">失败计数窗口（秒）</label><input id="set-lock-window" type="number" min="60" max="86400">
<label data-i18n="lset.retention">操作日志保留天数（0 = 不自动清理）</label><input id="set-oplog-ret" type="number" min="0" max="3650">
<button id="set-save" data-i18n="set.save">保存设置</button></div>
<div class="card"><h2 data-i18n="set.ports_title">监听端口（当前生效值）</h2>
<p class="muted" id="ports-line" data-i18n="set.ports_loading">读取中…</p>
<p class="muted" data-i18n="set.ports_desc">端口由启动参数决定，不在这里改：编辑程序目录下的 server.env（没有就从 server.env.example 复制一份），改 HBBS_PORT / HBBR_PORT / API_PORT / RELAY_SERVERS 后重启服务端。改端口后必须重新生成客户端（新客户端才会带新端口），并更新路由器端口转发；已生成的旧客户端会连不上新端口。换端口只能躲开针对默认端口的批量扫描，真正的安全仍靠服务器密钥与账号登录——知道新端口的人仍可注册 ID。</p></div>
<div class="card"><h2 data-i18n="set.svc_title">系统服务（Ubuntu）</h2>
<p class="muted" data-i18n="set.svc_desc">在程序目录执行下面命令，把服务端注册为 systemd 服务：开机自启、崩溃自动重启。服务跑的就是 start.sh，所以 server.env 里的端口与中继配置同样生效；升级时只需替换 hbbs / hbbr 两个文件，不用重装服务。</p>
<div style="font-family:monospace;background:var(--inset);border:1px solid var(--border);border-radius:6px;padding:10px">sudo ./install-service.sh<br>sudo ./uninstall-service.sh&nbsp;&nbsp;<span data-i18n="set.svc_remove"># 移除服务</span><br>systemctl status rustdesk-server-pro<br>journalctl -u rustdesk-server-pro -f&nbsp;&nbsp;<span data-i18n="set.svc_logs"># 看服务日志</span></div></div>
<div class="card"><h2 data-i18n="set.tpl_title">官方客户端模板</h2>
<p class="muted" id="tpl-status" data-i18n="set.tpl_checking">检查中…</p>
<label data-i18n="set.tpl_ver_label">版本（可空 = 最新版）</label><input id="tpl-ver" placeholder="如 1.4.2" data-i18n-ph="set.tpl_ver_ph">
<button id="tpl-btn" data-i18n="set.tpl_btn">下载/更新模板</button>
<div id="tpl-prog" style="display:none;margin-top:12px">
<div style="background:var(--surface-2);border:1px solid var(--border);border-radius:6px;height:14px;overflow:hidden">
<div id="tpl-bar" style="height:100%;width:0%;background:var(--accent);transition:width .5s"></div>
</div>
<p class="muted" id="tpl-detail"></p>
</div>
<p class="muted" data-i18n="set.tpl_desc">模板是官方 RustDesk Windows 安装程序，生成客户端时会在其基础上改文件名注入配置，不修改程序本身。下载会自动在多个 GitHub 加速镜像与直连之间切换（某个源太慢会自动换下一个）。</p></div>
<div class="card"><h2 data-i18n="set.upd_title">服务端版本更新</h2>
<p class="muted" id="upd-current" data-i18n="set.upd_loading">读取中…</p>
<div class="err" id="upd-err"></div>
<button id="upd-check" data-i18n="set.upd_check">检测更新</button>
<label style="display:flex;gap:8px;align-items:center;margin-top:8px"><input type="checkbox" id="upd-prerelease"> <span data-i18n="set.upd_prerelease">检测预览版</span></label>
<div id="upd-result" style="display:none;margin-top:12px"></div>
<div id="upd-prog" style="display:none;margin-top:12px">
<div style="background:var(--surface-2);border:1px solid var(--border);border-radius:10px;height:14px;overflow:hidden">
<div id="upd-bar" style="height:100%;width:0%;background:var(--accent);transition:width .5s"></div>
</div>
<p class="muted" id="upd-detail"></p>
</div>
<p class="muted" data-i18n="set.upd_desc">更新包来自本项目的 GitHub Releases，按当前平台自动选择。GitHub 加速用的是上方「GitHub 加速镜像前缀」设置，未配置时用内置镜像链。下载完成后新文件先暂存，点「立即重启」后由启动器（rdsvc / start.sh / start.ps1 / systemd）在重启时替换生效；直接运行 hbbs（无启动器托管）时，需手动把 hbbs.new / hbbr.new 改名覆盖原文件后再启动。</p></div>
</section>
<footer>
<h2 data-i18n="about.title">关于项目</h2>
<p class="muted" data-i18n="about.intro">自托管远程桌面服务端，内置账号体系、网页控制台、客户端生成、中继节点管理与连接审计。基于开源 RustDesk Server。</p>
<p class="muted"><span data-i18n="about.home_label">项目主页：</span><a href="https://github.com/wirh/rustdesk-server-pro" target="_blank" rel="noopener">github.com/wirh/rustdesk-server-pro</a></p>
</footer>
</div>
</div>
</div>

<script>
window.__pageTitleKey='app.title';
const $=id=>document.getElementById(id);
let ME=null;
async function api(url,opts={}){const r=await fetch(url,opts);if(r.status===401){location.href='/console/login';throw new Error('unauth');}return r.json();}
async function copyText(t,btn){let ok=false;try{await navigator.clipboard.writeText(t);ok=true;}catch(e){const ta=document.createElement('textarea');ta.value=t;ta.style.position='fixed';ta.style.opacity='0';document.body.appendChild(ta);ta.select();try{ok=document.execCommand('copy');}catch(_){}ta.remove();}if(btn){const o=btn.textContent;btn.textContent=ok?window.t('app.copied'):window.t('app.copy_failed');setTimeout(()=>btn.textContent=o,1200);}}
function esc(s){return String(s==null?'':s).replace(/[&<>"']/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]));}
function safeHttpUrl(u){try{const s=String(u==null?'':u),x=new URL(s,location.origin);return (x.protocol==='http:'||x.protocol==='https:')?s:'#';}catch(e){return '#';}}
// All console timestamps render in the UI language, 24-hour clock.
function fmtTime(ts){return new Date(ts*1000).toLocaleString(curLang()==='en'?'en-US':'zh-CN',{hour12:false});}
function fmtClock(d){return d.toLocaleTimeString(curLang()==='en'?'en-US':'zh-CN',{hour12:false});}
// v43: responsive-table wrapper (see the CSS comment above). Returns the
// opening markup for a table: a keyboard-scrollable region with an
// accessible name, a fixed-layout table whose column headers are also
// exposed as --label-N CSS variables for the stacked-card layout, and
// a thead/tbody structure. Header entries may be '' (no label for that
// column, e.g. an actions column). Close with TABLE_CLOSE.
function cssStr(s){return String(s).replace(/\\/g,'\\\\').replace(/'/g,"\\'");}
function tableOpen(label,headers,minW,attrs,colgroup){
  let st='min-width:'+minW+'px';
  headers.forEach((h,i)=>{if(h)st+=';--label-'+(i+1)+':\''+cssStr(h)+'\'';});
  const th=headers.map(h=>'<th>'+esc(h)+'</th>').join('');
  return '<div class="table-wrapper" tabindex="0" role="region" aria-label="'+esc(label)+'"><table'+(attrs?' '+attrs:'')+' style="'+st+'">'+(colgroup||'')+'<thead><tr>'+th+'</tr></thead><tbody>';
}
const TABLE_CLOSE='</tbody></table></div>';
// v44: click a truncated table cell to expand the full text in place,
// click again to collapse (single-line-overflow guide: do not rely on
// title alone, it is unreachable from the keyboard and on touch, so
// the click is the other route to the full text). Only cells that are
// actually truncated become interactive; tables re-render on every
// load, so a MutationObserver re-marks cells after each render and
// after section switches, and resize re-marks them too.
function toggleTrunc(td){
  const on=td.classList.toggle('expanded');
  td.setAttribute('aria-expanded',on?'true':'false');
}
function markTrunc(){
  document.querySelectorAll('td.trunc').forEach(td=>{
    if(td.classList.contains('expanded')){td.setAttribute('tabindex','0');td.setAttribute('aria-expanded','true');return;}
    if(td.scrollWidth>td.clientWidth+1){td.setAttribute('tabindex','0');td.setAttribute('aria-expanded','false');}
    else{td.removeAttribute('tabindex');td.removeAttribute('aria-expanded');}
  });
}
let truncTimer=null;
function scheduleMarkTrunc(){
  if(truncTimer)return;
  truncTimer=setTimeout(()=>{truncTimer=null;markTrunc();},50);
}
document.addEventListener('click',e=>{
  if(e.target.closest&&e.target.closest('button,a,input,select,textarea'))return;
  const td=e.target.closest?e.target.closest('td.trunc'):null;
  if(!td)return;
  if(!td.classList.contains('expanded')&&td.scrollWidth<=td.clientWidth+1)return;
  toggleTrunc(td);
});
document.addEventListener('keydown',e=>{
  if(e.key!=='Enter'&&e.key!==' ')return;
  const td=e.target;
  if(!td||td.tagName!=='TD'||!td.classList.contains('trunc'))return;
  if(!td.hasAttribute('tabindex'))return;
  e.preventDefault();
  toggleTrunc(td);
});
new MutationObserver(scheduleMarkTrunc).observe(document.documentElement,{childList:true,subtree:true,attributes:true,attributeFilter:['class']});
window.addEventListener('resize',scheduleMarkTrunc);
function loadFail(el,fnName,msg){el.innerHTML='<p class="err">'+window.t('app.load_failed')+(msg?(window.t('app.colon')+esc(msg)):'')+window.t('app.period')+'<button class="ghost" onclick="'+fnName+'()">'+window.t('app.retry')+'</button></p>';}
async function init(){
  applyI18n();
  applySbCollapsed();
  try{ ME=await api('/api/me'); }catch(e){ if(e.message!=='unauth')$('who').textContent=t('app.load_fail_refresh'); return; }
  if(!ME.ok){location.href='/console/login';return;}
  $('who').textContent=ME.username+(ME.is_admin?t('app.who_admin'):'');
  renderWhoAvatar();
  if(!ME.is_admin){document.querySelectorAll('.adminonly').forEach(e=>e.style.display='none');}
  loadOverview(); loadDevices();
  if(ME.mfa_required&&!ME.mfa_enabled){$('mfa-card').style.display='';loadMfa();}
  window.addEventListener('hashchange',routeFromHash);
  routeFromHash();
}
window.__onLangChange=()=>{
  syncThemeBtn();syncLangBtn();
  if(ME)$('who').textContent=ME.username+(ME.is_admin?t('app.who_admin'):'');
  const active=document.querySelector('nav button.active');
  const s=active?active.dataset.s:'overview';
  setTopTitle(s);applySbCollapsed();
  if(s==='overview')loadOverview(); if(s==='devices')loadDevices();
  if(s==='relays')loadDevices();
  if(s==='logs'){if(ME&&ME.is_admin){loadOpLog(LOG_PAGE);loadLocks();}loadPresence(PRES_PAGE);}
  if(s==='audit')loadAuditCurrent();
  if(s==='users')loadUsers(); if(s==='tokens')loadTokens();
  if(s==='genclient'){loadGen();loadCfg();loadDl();} if(s==='settings')loadSettings();
  if(RELAY_DETAIL_ID)showRelay(RELAY_DETAIL_ID);
  renderWhoAvatar();
  syncDevDetailsToggle();
};
// v38: hash routing — the console section lives in the URL (#/devices,
// #/devices/relay-3), so a refresh or browser back/forward restores the
// same view instead of always landing on overview.
const SECTIONS=['overview','devices','audit','users','tokens','genclient','settings','relays','logs'];
function sectionAllowed(s){
  if(SECTIONS.indexOf(s)<0)return false;
  if(s==='users'||s==='settings'||s==='relays')return !!(ME&&ME.is_admin);
  return true;
}
function parseHash(){
  const m=(location.hash||'').match(/^#\/([a-z]+)(?:\/relay-(\d+))?$/);
  if(!m||!sectionAllowed(m[1]))return {s:'overview',relay:null};
  // Relay detail moved to its own page in the console refresh; the
  // pre-refresh deep link #/devices/relay-N keeps working and is
  // canonicalized to #/relays/relay-N by routeFromHash.
  if(m[1]==='devices'&&m[2])return {s:'relays',relay:parseInt(m[2],10)};
  return {s:m[1],relay:(m[1]==='relays'&&m[2])?parseInt(m[2],10):null};
}
function showSection(s,relay){
  setTopTitle(s);
  document.querySelectorAll('nav button').forEach(x=>x.classList.remove('active'));
  const btn=document.querySelector('nav button[data-s="'+s+'"]');
  if(btn)btn.classList.add('active');
  document.querySelectorAll('section').forEach(x=>x.classList.remove('active'));
  $('s-'+s).classList.add('active');
  if(s!=='relays')closeRelayDetail();
  if(s==='overview')loadOverview();
  if(s==='devices')loadDevices();
  if(s==='relays'){
    if(relay){ loadDevices().then(()=>{ const r=parseHash(); if(r.s==='relays'&&r.relay===relay&&RELAY_DETAIL_ID!==relay)showRelay(relay); }); }
    else{ closeRelayDetail(); loadDevices(); }
  }
  if(s==='logs'){ if(ME&&ME.is_admin){ loadOpLog(LOG_PAGE); loadLocks(); } loadPresence(PRES_PAGE); }
  if(s==='audit')loadAuditCurrent();
  if(s==='users')loadUsers(); if(s==='tokens')loadTokens();
  if(s==='genclient'){loadGen();loadCfg();loadDl();} if(s==='settings')loadSettings();
}
function routeFromHash(){
  const r=parseHash();
  const want=r.relay?'#/relays/relay-'+r.relay:'#/'+r.s;
  if(location.hash&&location.hash!==want)history.replaceState(null,'',want);
  showSection(r.s,r.relay);
}
// v46: sidebar collapse (Vben layout). The collapsed state persists in
// localStorage; under 1024px the sidebar is an icon rail by CSS and
// the toggle is hidden, so there is nothing to sync from JS.
const SB=$('sidebar');
let sbCollapsed=false;
try{sbCollapsed=localStorage.getItem('rdp-sb-collapsed')==='1';}catch(e){}
function applySbCollapsed(){
  SB.classList.toggle('collapsed',sbCollapsed);
  const b=$('sb-collapse');
  const k=sbCollapsed?'nav.expand':'nav.collapse';
  b.textContent=sbCollapsed?'»':'«';
  b.setAttribute('aria-label',t(k));
  b.title=t(k);
  b.setAttribute('aria-expanded',sbCollapsed?'false':'true');
}
function setTopTitle(s){const el=$('topbar-title');if(el)el.textContent=t('nav.'+s);}
$('sb-collapse').onclick=()=>{
  sbCollapsed=!sbCollapsed;
  try{localStorage.setItem('rdp-sb-collapsed',sbCollapsed?'1':'0');}catch(e){}
  applySbCollapsed();
};
document.querySelectorAll('nav button').forEach(b=>b.onclick=()=>{
  const h='#/'+b.dataset.s;
  if(location.hash===h)routeFromHash(); else location.hash=h;
});
$('dev-refresh').onclick=()=>loadDevices();
// Device list state: cached payload for client-side filters, a 30 s
// auto-refresh (only while the devices section is visible), and a
// stale flag when the data is over 60 s old.
let DEV_CACHE=null,DEV_FILTER='all',DEV_TIMER=null,DEV_LAST_LOAD=0,DEV_RENDERED=[];
function devIsOnline(d,now){return (now-d.last_seen)<300;}
function renderDevStat(){
  if(!ME||!ME.is_admin||!DEV_CACHE)return;
  const devs=DEV_CACHE.devices||[];
  const online=devs.filter(d=>devIsOnline(d,DEV_CACHE.now)).length;
  $('stat-devices').textContent=t('ov.dev_online').replace('{o}',online).replace('{t}',devs.length);
}
function renderDevices(){
  const j=DEV_CACHE; if(!j)return;
  let list=j.devices||[];
  if(DEV_FILTER==='online')list=list.filter(d=>devIsOnline(d,j.now));
  else if(DEV_FILTER==='offline')list=list.filter(d=>!devIsOnline(d,j.now));
  else if(DEV_FILTER==='unbound')list=list.filter(d=>!d.username);
  DEV_RENDERED=list;
  if(!list.length){$('dev-list').innerHTML='<p class="muted">'+t('dev.empty')+'</p>';return;}
  const admin=!!(ME&&ME.is_admin);
  $('dev-list').innerHTML=tableOpen(t('dev.title'),[t('dev.id'),t('dev.status'),t('dev.hostname'),t('dev.os'),t('dev.owner'),t('dev.version'),t('dev.last_seen'),t('dev.last_relay')],820,'','<colgroup><col style="width:10%"><col style="width:8%"><col style="width:15%"><col style="width:13%"><col style="width:14%"><col style="width:7%"><col style="width:16%"><col style="width:17%"></colgroup>')+
    list.map((d,i)=>`<tr><td>${esc(d.device_id)}</td><td>${devIsOnline(d,j.now)?'<span class="pill on">'+t('dev.online')+'</span>':'<span class="pill off">'+t('dev.offline')+'</span>'}</td><td class="trunc" title="${esc(d.hostname||'')}">${esc(d.hostname||'')}</td><td class="trunc" title="${esc(d.os||'')}"><span class="os-chip">${esc(d.os||'')}</span></td>${devOwnerCell(d,i,admin)}<td>${esc(d.version||'')}</td><td class="trunc" title="${esc(d.last_seen?fmtTime(d.last_seen):'-')}">${d.last_seen?fmtTime(d.last_seen):'-'}</td><td class="trunc" title="${esc(d.last_relay||'-')}">${esc(d.last_relay||'-')}</td></tr>`).join('')+TABLE_CLOSE;
  syncDevDetailsToggle();
}
function devOwnerCell(d,i,admin){
  const name=d.username?esc(d.username):'<span class=muted>'+t('dev.unbound')+'</span>';
  const badge=d.owner_source==='manual'?'<span class="badge">'+t('dev.manual')+'</span>':'';
  if(!admin)return '<td class="trunc" title="'+esc(d.username||t('dev.unbound'))+'">'+name+badge+'</td>';
  return '<td>'+name+badge+' <button type="button" class="ghost" onclick="openDevOwner('+i+')">'+t('dev.owner_edit')+'</button></td>';
}
let DEV_OWNER_TARGET=null;
async function openDevOwner(i){
  const d=DEV_RENDERED[i]; if(!d)return;
  let j; try{ j=await api('/api/admin/users'); }catch(e){ if(e.message!=='unauth')showToast(t('app.network_err'),'err'); return; }
  if(!j.ok){ showToast(j.error||t('app.op_failed'),'err'); return; }
  DEV_OWNER_TARGET=d;
  $('dev-owner-device').textContent=(d.hostname?d.hostname+' · ':'')+d.device_id;
  $('dev-owner-err').textContent='';
  const sel=$('dev-owner-select'); sel.innerHTML='';
  const unbound=document.createElement('option'); unbound.value=''; unbound.textContent=t('dev.unbound'); sel.appendChild(unbound);
  (j.users||[]).filter(u=>!u.disabled).forEach(u=>{const o=document.createElement('option');o.value=u.username;o.textContent=u.username;sel.appendChild(o);});
  sel.value=d.username||'';
  if(sel.value!==(d.username||''))sel.value='';
  $('dev-owner-dialog').showModal();
  sel.focus();
}
$('dev-owner-cancel').onclick=()=>$('dev-owner-dialog').close();
$('dev-owner-form').addEventListener('submit',async e=>{
  e.preventDefault();
  const d=DEV_OWNER_TARGET; if(!d)return;
  const btn=$('dev-owner-save'); if(btn.disabled)return; btn.disabled=true;
  try{
    const j=await api('/api/admin/devices/owner',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({device_id:d.device_id,uuid:d.uuid,username:$('dev-owner-select').value})});
    if(j.ok){ $('dev-owner-dialog').close(); showToast(t('set.saved'),'ok'); loadDevices(); }
    else $('dev-owner-err').textContent=j.error||t('app.op_failed');
  }catch(err){ if(err.message!=='unauth')$('dev-owner-err').textContent=t('app.network_err'); }
  btn.disabled=false;
});
function syncDevDetailsToggle(){
  const b=$('dev-details-toggle'); if(!b)return;
  const wrap=document.querySelector('#dev-list .table-wrapper');
  b.textContent=t(wrap&&wrap.classList.contains('show-all')?'dev.hide_details':'dev.show_details');
}
document.querySelectorAll('[data-devfilter]').forEach(b=>b.onclick=()=>{
  DEV_FILTER=b.dataset.devfilter;
  document.querySelectorAll('[data-devfilter]').forEach(x=>x.classList.toggle('active',x===b));
  renderDevices();
});
$('dev-details-toggle').onclick=()=>{
  const wrap=document.querySelector('#dev-list .table-wrapper');
  if(!wrap)return;
  wrap.classList.toggle('show-all');
  syncDevDetailsToggle();
};
function devAutoTick(){
  if($('s-devices').classList.contains('active')&&document.visibilityState==='visible'){
    const y=window.scrollY;
    loadDevices().then(()=>{window.scrollTo(0,y);});
  }else if(DEV_LAST_LOAD&&Date.now()-DEV_LAST_LOAD>60000){
    const st=$('dev-stale'); if(st)st.hidden=false;
  }
}
if(!DEV_TIMER)DEV_TIMER=setInterval(devAutoTick,30000);
document.addEventListener('visibilitychange',()=>{if(document.visibilityState==='visible'&&$('s-devices').classList.contains('active'))loadDevices();});
$('logout').onclick=async()=>{try{await api('/api/auth/logout',{method:'POST'});}catch(e){} location.href='/console/login';};
$('pwdchg').onclick=()=>{
  const c=$('pwd-card');
  const show=c.style.display==='none';
  c.style.display=show?'':'none';
  if(show){$('pwd-old').focus();c.scrollIntoView({behavior:'smooth'});}
};
$('pwd-submit').onclick=async()=>{
  const btn=$('pwd-submit'); if(btn.disabled)return; btn.disabled=true;
  $('pwd-err').textContent='';$('pwd-ok').textContent='';
  const old=$('pwd-old').value, nw=$('pwd-new').value, cf=$('pwd-confirm').value;
  if(!old){$('pwd-err').textContent=t('pwd.empty_old');btn.disabled=false;return;}
  if(nw.length<6){$('pwd-err').textContent=t('pwd.short');btn.disabled=false;return;}
  if(nw!==cf){$('pwd-err').textContent=t('pwd.mismatch');btn.disabled=false;return;}
  try{
    const j=await api('/api/auth/change-password',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({old_password:old,new_password:nw})});
    if(j.ok){$('pwd-old').value='';$('pwd-new').value='';$('pwd-confirm').value='';$('pwd-ok').textContent=t('pwd.ok');}else{$('pwd-err').textContent=j.error||t('app.failed');}
  }catch(e){ if(e.message!=='unauth')$('pwd-err').textContent=t('app.network_err'); }
  btn.disabled=false;
};
$('pwd-cancel').onclick=()=>{
  $('pwd-old').value='';$('pwd-new').value='';$('pwd-confirm').value='';
  $('pwd-err').textContent='';$('pwd-ok').textContent='';
  $('pwd-card').style.display='none';
};
let MFA_CODES=[];
function mfaShowCodes(codes){MFA_CODES=codes;$('mfa-codes').textContent=codes.join('\n');$('mfa-recovery').style.display='';}
async function loadMfa(){
  const j=await api('/api/me/mfa'); if(!j.ok)return;
  $('mfa-status').textContent=t('mfa.title')+': '+(j.enabled?t('mfa.on'):t('mfa.off'))+(j.enabled?' · '+t('mfa.left')+' '+j.recovery_left:'')+((j.required&&!j.enabled)?' · '+t('mfa.required'):'');
  $('mfa-setup').style.display=j.enabled?'none':'';
  $('mfa-manage').style.display=j.enabled?'':'none';
  if(!j.enabled&&!$('mfa-secret').value){
    const s=await api('/api/me/mfa/setup',{method:'POST'});
    if(s.ok){$('mfa-secret').value=s.secret;drawQr('mfa-qr',s.uri);}
  }
}
function drawQr(id,text){
  const cv=$(id);if(!cv)return;let qr=null;
  for(let tn=1;tn<=40&&!qr;tn++){try{const q=qrcode(tn,'M');q.addData(text);q.make();qr=q;}catch(e){}}
  if(!qr)return;const n=qr.getModuleCount(),m=4,cell=4,size=(n+2*m)*cell;
  cv.width=size;cv.height=size;const ctx=cv.getContext('2d');if(!ctx)return;
  ctx.fillStyle='#ffffff';ctx.fillRect(0,0,size,size);ctx.fillStyle='#000000';
  for(let r=0;r<n;r++)for(let c=0;c<n;c++)if(qr.isDark(r,c))ctx.fillRect((c+m)*cell,(r+m)*cell,cell,cell);
}
$('mfachg').onclick=async()=>{
  const c=$('mfa-card');const show=c.style.display==='none';
  c.style.display=show?'':'none';
  if(show){$('mfa-err').textContent='';$('mfa-ok').textContent='';await loadMfa();c.scrollIntoView({behavior:'smooth'});}
};
$('mfa-close').onclick=()=>{$('mfa-card').style.display='none';};
$('mfa-copy').onclick=e=>copyText($('mfa-secret').value,e.target);
$('mfa-enable').onclick=async()=>{
  $('mfa-err').textContent='';
  const j=await api('/api/me/mfa/enable',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({code:$('mfa-enable-code').value})});
  if(j.ok){$('mfa-ok').textContent=t('mfa.on');mfaShowCodes(j.recovery_codes);$('mfa-secret').value='';await loadMfa();}
  else $('mfa-err').textContent=j.error||t('app.failed');
};
async function mfaManage(path){
  $('mfa-err').textContent='';
  const j=await api(path,{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({password:$('mfa-pwd').value,code:$('mfa-manage-code').value})});
  if(j.ok){$('mfa-pwd').value='';$('mfa-manage-code').value='';if(j.recovery_codes)mfaShowCodes(j.recovery_codes);await loadMfa();}
  else $('mfa-err').textContent=j.error||t('app.failed');
}
$('mfa-regen').onclick=()=>mfaManage('/api/me/mfa/recovery');
$('mfa-disable').onclick=()=>mfaManage('/api/me/mfa/disable');
$('mfa-download').onclick=()=>{
  const blob=new Blob([MFA_CODES.join('\n')+'\n'],{type:'text/plain'});
  const a=document.createElement('a');a.href=URL.createObjectURL(blob);a.download='recovery-codes.txt';a.click();URL.revokeObjectURL(a.href);
};

// ---- small top toast (brief hints, no modal popups) ----
let toastTimer=null;
function showToast(msg,kind){
  const el=$('toast');
  el.textContent=(kind==='ok'?'✓ ':'')+msg;
  el.className=kind==='ok'?'ok':kind==='err'?'err':'';
  el.style.display='block';
  if(toastTimer)clearTimeout(toastTimer);
  toastTimer=setTimeout(()=>{el.style.display='none';},2500);
}

// ---- shared confirm / password dialogs (native <dialog>, same
// styling as the avatar dialog; replaces confirm()/prompt()/alert()
// so feedback stays in-page and in-theme) ----
let __confirmResolve=null;
function openConfirm(msg,okLabel,danger){
  return new Promise(res=>{
    __confirmResolve=res;
    $('confirm-msg').textContent=msg;
    const ok=$('confirm-ok');
    ok.textContent=okLabel;
    ok.className=danger===false?'':'danger';
    $('confirm-dialog').showModal();
  });
}
$('confirm-cancel').onclick=()=>{$('confirm-dialog').close();};
$('confirm-ok').onclick=()=>{if(__confirmResolve){__confirmResolve(true);__confirmResolve=null;}$('confirm-dialog').close();};
$('confirm-dialog').addEventListener('close',()=>{if(__confirmResolve){__confirmResolve(false);__confirmResolve=null;}});
let __pwdResolve=null;
function openPwdDialog(name){
  return new Promise(res=>{
    __pwdResolve=res;
    $('pwd-dialog-msg').textContent=t('usr.pwd_prompt').replace('{n}',name);
    $('pwd-dialog-input').value='';
    $('pwd-dialog-err').textContent='';
    $('pwd-dialog').showModal();
    $('pwd-dialog-input').focus();
  });
}
$('pwd-dialog-cancel').onclick=()=>{$('pwd-dialog').close();};
$('pwd-dialog-ok').onclick=()=>{
  const v=$('pwd-dialog-input').value;
  if(v.length<6){$('pwd-dialog-err').textContent=t('pwd.short');return;}
  if(__pwdResolve){__pwdResolve(v);__pwdResolve=null;}
  $('pwd-dialog').close();
};
$('pwd-dialog').addEventListener('close',()=>{if(__pwdResolve){__pwdResolve(null);__pwdResolve=null;}});

// ---- theme (light / dark / system, persisted in localStorage) ----
// The topbar control is an icon button: a click cycles
// light -> dark -> system; the icon and title follow the mode.
const THEME_MODES=['light','dark','system'];
const THEME_ICONS={
light:'<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"><circle cx="8" cy="8" r="3"/><path d="M8 1.6v1.7M8 12.7v1.7M1.6 8h1.7M12.7 8h1.7M3.4 3.4l1.2 1.2M11.4 11.4l1.2 1.2M12.6 3.4l-1.2 1.2M4.6 11.4l-1.2 1.2"/></svg>',
dark:'<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><path d="M13.4 10.4A5.9 5.9 0 1 1 5.6 2.6a4.7 4.7 0 0 0 7.8 7.8z"/></svg>',
system:'<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><rect x="1.8" y="2.8" width="12.4" height="9" rx="1.2"/><path d="M6 14.6h4M8 11.8v2.8"/></svg>'};
let themeMode='system';
try{themeMode=localStorage.getItem('rdp-theme')||'system';}catch(e){}
if(THEME_MODES.indexOf(themeMode)<0)themeMode='system';
function syncThemeBtn(){
  const b=$('theme-btn'); if(!b)return;
  b.innerHTML=THEME_ICONS[themeMode];
  b.title=t('theme.'+themeMode);
  b.setAttribute('aria-label',t('theme.'+themeMode));
}
$('theme-btn').onclick=()=>{
  themeMode=THEME_MODES[(THEME_MODES.indexOf(themeMode)+1)%THEME_MODES.length];
  document.documentElement.dataset.theme=themeMode;
  try{localStorage.setItem('rdp-theme',themeMode);}catch(e){}
  syncThemeBtn();
};
syncThemeBtn();

// ---- language (topbar globe icon toggles zh <-> en) ----
function syncLangBtn(){
  const b=$('lang-btn'); if(!b)return;
  const name=curLang()==='zh'?'中文':'English';
  b.title=name;
  b.setAttribute('aria-label',name);
}
$('lang-btn').onclick=()=>{setLang(curLang()==='zh'?'en':'zh');};
syncLangBtn();

// ---- topbar user menu (avatar / change password / logout) ----
const userMenu=$('user-menu');
const userMenuBtn=$('user-menu-btn');
function closeUserMenu(){userMenu.hidden=true;userMenuBtn.setAttribute('aria-expanded','false');}
userMenuBtn.onclick=e=>{
  e.stopPropagation();
  if(userMenu.hidden){userMenu.hidden=false;userMenuBtn.setAttribute('aria-expanded','true');}
  else closeUserMenu();
};
document.addEventListener('click',e=>{
  if(!userMenu.hidden&&!(e.target.closest&&e.target.closest('.user-menu-wrap')))closeUserMenu();
});
document.addEventListener('keydown',e=>{if(e.key!=='Escape')return;closeUserMenu();if(SB.classList.contains('open')){closeDrawer();$('menu-btn').focus();}});
userMenu.addEventListener('click',()=>closeUserMenu());

// ---- topbar search: devices + users from the console's own
// account-scoped endpoints (same data the devices/users pages show).
const searchInput=$('top-search');
const searchBox=$('search-results');
let searchTimer=null,searchSeq=0,searchActive=-1;
function closeSearch(){searchBox.hidden=true;searchBox.innerHTML='';searchActive=-1;searchInput.removeAttribute('aria-activedescendant');searchInput.setAttribute('aria-expanded','false');}
async function runSearch(q){
  const seq=++searchSeq;
  let devs=[],users=[];
  try{const j=await api('/api/devices'); if(j&&j.ok)devs=j.devices||[];}
  catch(e){ if(e.message==='unauth')return; }
  if(ME&&ME.is_admin){
    try{const j=await api('/api/admin/users'); if(j&&j.ok)users=j.users||[];}
    catch(e){ if(e.message==='unauth')return; }
  }
  if(seq!==searchSeq||document.activeElement!==searchInput)return;
  searchActive=-1;searchInput.removeAttribute('aria-activedescendant');
  const needle=q.toLowerCase();
  const dm=devs.filter(d=>[d.device_id,d.hostname,d.username,d.last_relay].some(v=>(v||'').toLowerCase().includes(needle))).slice(0,6);
  const um=users.filter(u=>(u.username||'').toLowerCase().includes(needle)).slice(0,5);
  if(!dm.length&&!um.length){
    searchBox.innerHTML='<div class="srch-empty">'+esc(t('search.empty'))+'</div>';
    searchBox.hidden=false;
    searchInput.setAttribute('aria-expanded','true');
    return;
  }
  let h='';
  if(dm.length){
    h+='<div class="srch-group">'+esc(t('search.devices'))+'</div>'+dm.map((d,i)=>'<button type="button" class="srch-item" role="option" id="srch-item-d'+i+'" aria-selected="false" data-kind="dev" data-id="'+esc(d.device_id)+'"><span>'+esc(d.hostname||d.device_id)+'</span><span class="sub">'+esc(d.device_id)+(d.username?' · '+esc(d.username):'')+(d.last_relay?' · '+esc(d.last_relay):'')+'</span></button>').join('');
  }
  if(um.length){
    h+='<div class="srch-group">'+esc(t('search.users'))+'</div>'+um.map((u,i)=>'<button type="button" class="srch-item" role="option" id="srch-item-u'+i+'" aria-selected="false" data-kind="usr" data-id="'+esc(u.username)+'"><span>'+esc(u.username)+'</span><span class="sub">'+esc(u.is_admin?t('usr.admin'):t('usr.regular'))+'</span></button>').join('');
  }
  searchBox.innerHTML=h;
  searchBox.hidden=false;
  searchInput.setAttribute('aria-expanded','true');
}
function locateInTable(section,wrapSel,text){
  if(location.hash==='#/'+section)routeFromHash(); else location.hash='#/'+section;
  let tries=0;
  const iv=setInterval(()=>{
    tries++;
    const wrap=document.querySelector(wrapSel);
    const cell=wrap?Array.from(wrap.querySelectorAll('td')).find(td=>td.textContent.includes(text)):null;
    if(cell){
      clearInterval(iv);
      const tr=cell.closest('tr');
      tr.classList.add('srch-hit');
      tr.scrollIntoView({block:'center',behavior:'smooth'});
      setTimeout(()=>tr.classList.remove('srch-hit'),2600);
    }else if(tries>15)clearInterval(iv);
  },200);
}
searchInput.addEventListener('input',()=>{
  const q=searchInput.value.trim();
  if(searchTimer)clearTimeout(searchTimer);
  if(!q){closeSearch();return;}
  searchTimer=setTimeout(()=>runSearch(q),220);
});
function setSearchActive(i){
  const items=searchBox.querySelectorAll('.srch-item');
  if(!items.length){searchActive=-1;return;}
  searchActive=Math.max(0,Math.min(i,items.length-1));
  items.forEach((it,j)=>{it.classList.toggle('active',j===searchActive);it.setAttribute('aria-selected',j===searchActive?'true':'false');});
  const cur=items[searchActive];
  if(cur.id)searchInput.setAttribute('aria-activedescendant',cur.id);
}
searchInput.addEventListener('keydown',e=>{
  if(e.key==='Escape'){closeSearch();searchInput.blur();}
  else if(e.key==='ArrowDown'){e.preventDefault();setSearchActive(searchActive+1);}
  else if(e.key==='ArrowUp'){e.preventDefault();setSearchActive(searchActive-1);}
  else if(e.key==='Enter'){const items=searchBox.querySelectorAll('.srch-item');const f=searchActive>=0?items[searchActive]:items[0];if(f)f.click();}
});
searchBox.addEventListener('click',e=>{
  const b=e.target.closest?e.target.closest('.srch-item'):null;
  if(!b)return;
  const kind=b.getAttribute('data-kind'),id=b.getAttribute('data-id');
  closeSearch();
  searchInput.value='';
  if(kind==='dev')locateInTable('devices','#dev-list',id);
  else locateInTable('users','#user-list',id);
});
document.addEventListener('click',e=>{
  if(e.target.closest&&!e.target.closest('.search-wrap'))closeSearch();
});

// ---- mobile drawer ----
const sbOverlay=$('sb-overlay');
function closeDrawer(){SB.classList.remove('open');sbOverlay.classList.remove('show');}
$('menu-btn').onclick=()=>{SB.classList.add('open');sbOverlay.classList.add('show');const f=SB.querySelector('nav button');if(f)f.focus();};
sbOverlay.onclick=closeDrawer;
document.querySelectorAll('nav button').forEach(b=>b.addEventListener('click',closeDrawer));

// ---- avatars ----
// Preset ids mirror the server-side AVATAR_PRESETS list; each preset
// is a small inline SVG (background + simple glyph), rendered at any
// size. Uploaded avatars are data: URLs and render as <img>.
const AV_PRESETS={
cat:{bg:'#f59e0b',fg:'#fff7ed',d:'M20 30c-6 0-10-5-10-11 0-2 1-4 2-5C11 10 15 7 20 7s9 3 11 7c1 1 2 3 2 5 0 6-4 11-10 11zM16 17h.1M24 17h.1M20 21c1 1 2 1 3 0'},
fox:{bg:'#ea580c',fg:'#fff7ed',d:'M8 8l8 5h8l8-5-2 12c-1 6-5 10-10 10S11 26 10 20L8 8zM16 20h.1M24 20h.1'},
owl:{bg:'#0ea5e9',fg:'#f0f9ff',d:'M20 6c7 0 12 5 12 13 0 8-5 13-12 13S8 27 8 19C8 11 13 6 20 6zM15 18h.1M25 18h.1M20 22v3'},
panda:{bg:'#334155',fg:'#f8fafc',d:'M12 10a4 4 0 1 1 3-6M28 10a4 4 0 1 0-3-6M20 8c7 0 11 5 11 12s-4 12-11 12S9 27 9 20s4-12 11-12zM15 19h.1M25 19h.1M20 24h.1'},
robot:{bg:'#6366f1',fg:'#eef2ff',d:'M20 4v5M14 9h12a6 6 0 0 1 6 6v8a6 6 0 0 1-6 6H14a6 6 0 0 1-6-6v-8a6 6 0 0 1 6-6zM16 18h.1M24 18h.1M16 24h8'},
frog:{bg:'#22c55e',fg:'#f0fdf4',d:'M13 12a5 5 0 1 1 2-8M27 12a5 5 0 1 0-2-8M20 10c7 0 12 4 12 10s-5 10-12 10S8 26 8 20s5-10 12-10zM15 20h.1M25 20h.1'},
whale:{bg:'#0284c7',fg:'#f0f9ff',d:'M6 22c0-6 6-11 13-11 4 0 7 1 9 3l6-3-1 6c3 2 5 5 5 8 0 7-6 12-14 12S6 29 6 22zM14 19h.1'},
rocket:{bg:'#7c3aed',fg:'#f5f3ff',d:'M20 4c4 3 6 8 6 14l-6 6-6-6c0-6 2-11 6-14zM20 12a2.5 2.5 0 1 0 0 5 2.5 2.5 0 0 0 0-5zM14 24l-4 4M26 24l4 4'},
planet:{bg:'#0891b2',fg:'#ecfeff',d:'M20 10a8 8 0 1 1 0 16 8 8 0 0 1 0-16zM5 26c8 3 22 3 30-2M8 15c6-3 18-3 24 1'},
mountain:{bg:'#0d9488',fg:'#f0fdfa',d:'M4 30L16 12l5 7 4-5 11 16H4zM16 12l2 3'},
bolt:{bg:'#eab308',fg:'#fefce8',d:'M22 4L8 22h8l-2 8L28 14h-8l2-10z'},
leaf:{bg:'#65a30d',fg:'#f7fee7',d:'M32 8C20 8 10 14 9 26c0 2 0 4 1 6 1-2 2-4 4-5C18 30 30 22 32 8zM12 28C16 20 22 14 28 11'}};
function avatarHtml(v,size){
  size=size||32;
  if(v&&v.indexOf('data:')===0)return '<span class="avatar" style="width:'+size+'px;height:'+size+'px"><img src="'+v+'" alt=""></span>';
  const p=AV_PRESETS[v]||AV_PRESETS.cat;
  return '<span class="avatar" style="width:'+size+'px;height:'+size+'px"><svg viewBox="0 0 40 40"><rect width="40" height="40" fill="'+p.bg+'"/><path d="'+p.d+'" fill="none" stroke="'+p.fg+'" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"/></svg></span>';
}
function renderWhoAvatar(){
  if(!ME)return;
  $('who-av').innerHTML=avatarHtml(ME.avatar,30);
  const ua=$('um-av'); if(ua)ua.innerHTML=avatarHtml(ME.avatar,36);
  const un=$('um-name'); if(un)un.textContent=ME.username;
  const us=$('um-sub'); if(us)us.textContent=ME.is_admin?t('usr.admin'):t('usr.regular');
}
$('avamenu').onclick=()=>{
  $('av-err').textContent='';
  $('av-grid').innerHTML=Object.keys(AV_PRESETS).map(k=>'<button type="button" class="av-opt'+(ME&&ME.avatar===k?' sel':'')+'" data-av="'+k+'" title="'+k+'">'+avatarHtml(k,44)+'</button>').join('');
  document.querySelectorAll('.av-opt').forEach(b=>b.onclick=()=>saveAvatar(b.dataset.av));
  $('av-dialog').showModal();
};
$('av-close').onclick=()=>$('av-dialog').close();
async function saveAvatar(v){
  $('av-err').textContent='';
  try{
    const j=await api('/api/me/avatar',{method:'PATCH',headers:{'Content-Type':'application/json'},body:JSON.stringify({avatar:v})});
    if(j.ok){ME.avatar=j.avatar;renderWhoAvatar();$('av-dialog').close();}
    else $('av-err').textContent=j.error||t('app.failed');
  }catch(e){ if(e.message!=='unauth')$('av-err').textContent=t('app.network_err'); }
}
$('av-file').onchange=()=>{
  const f=$('av-file').files[0]; if(!f)return;
  const img=new Image();
  img.onload=()=>{
    const c=document.createElement('canvas');
    const s=Math.min(1,128/Math.max(img.width,img.height));
    c.width=Math.max(1,Math.round(img.width*s)); c.height=Math.max(1,Math.round(img.height*s));
    c.getContext('2d').drawImage(img,0,0,c.width,c.height);
    URL.revokeObjectURL(img.src);
    saveAvatar(c.toDataURL('image/png'));
  };
  img.onerror=()=>{$('av-err').textContent=t('av.bad_image');};
  img.src=URL.createObjectURL(f);
};

// ---- log management ----
let LOG_PAGE=1;
const OP_ACTIONS=['login_ok','login_fail','logout','change_password','reset_password','create_user','delete_user','settings_save','gen_client','delete_gen_client','delete_token','delete_relay','unlock','oplog_clear','device_bind','device_unbind','mfa_enable','mfa_disable','mfa_recovery','mfa_reset'];
(function(){
  const sel=$('log-action');
  OP_ACTIONS.forEach(a=>{const o=document.createElement('option');o.value=a;o.textContent='';o.dataset.i18n='log.act.'+a;sel.appendChild(o);});
})();
function logRange(){
  let from=0,to=0;
  const f=$('log-from').value, tv=$('log-to').value;
  if(f)from=Math.floor(new Date(f+'T00:00:00').getTime()/1000);
  if(tv)to=Math.floor(new Date(tv+'T23:59:59').getTime()/1000);
  return {from:from,to:to};
}
async function loadOpLog(page){
  LOG_PAGE=page||1;
  const r=logRange();
  const qs=new URLSearchParams({page:LOG_PAGE,page_size:50,user:$('log-user').value.trim(),action:$('log-action').value});
  if(r.from)qs.set('from',r.from); if(r.to)qs.set('to',r.to);
  let j; try{ j=await api('/api/admin/op-log?'+qs.toString()); }catch(e){ if(e.message!=='unauth')loadFail($('log-list'),'loadOpLog'); return; }
  if(!j.ok){ loadFail($('log-list'),'loadOpLog',j.error); return; }
  if(!j.items.length){ $('log-list').innerHTML='<p class="muted">'+t('log.empty')+'</p>'; }
  else{
    $('log-list').innerHTML=tableOpen(t('log.op_title'),[t('log.time'),t('usr.username'),t('log.ip'),t('log.action'),t('log.detail')],760,'','<colgroup><col style="width:18%"><col style="width:13%"><col style="width:14%"><col style="width:12%"><col style="width:43%"></colgroup>')+
    j.items.map(x=>'<tr><td class="trunc" title="'+esc(fmtTime(x.ts))+'">'+fmtTime(x.ts)+'</td><td class="trunc" title="'+esc(x.username)+'">'+esc(x.username)+'</td><td class="trunc" title="'+esc(x.ip||'-')+'">'+esc(x.ip||'-')+'</td><td>'+esc(t('log.act.'+x.action)===('log.act.'+x.action)?x.action:t('log.act.'+x.action))+'</td><td class="trunc" title="'+esc(x.detail||'')+'">'+esc(x.detail||'')+'</td></tr>').join('')+TABLE_CLOSE;
  }
  const pages=Math.max(1,Math.ceil(j.total/50));
  $('log-pager').innerHTML=(LOG_PAGE>1?'<button class="ghost" onclick="loadOpLog('+(LOG_PAGE-1)+')">'+t('aud.prev')+'</button> ':'')+'<span class="muted">'+LOG_PAGE+' / '+pages+' · '+j.total+'</span>'+(LOG_PAGE<pages?' <button class="ghost" onclick="loadOpLog('+(LOG_PAGE+1)+')">'+t('aud.next')+'</button>':'');
}
let PRES_PAGE=1;
async function loadPresence(page){
  PRES_PAGE=page||1;
  const qs=new URLSearchParams({page:PRES_PAGE,page_size:50,q:$('pres-q').value.trim()});
  let j; try{ j=await api('/api/presence?'+qs.toString()); }catch(e){ if(e.message!=='unauth')loadFail($('pres-list'),'loadPresence'); return; }
  if(!j.ok){ loadFail($('pres-list'),'loadPresence',j.error); return; }
  if(!j.items.length){ $('pres-list').innerHTML='<p class="muted">'+t('log.empty')+'</p>'; }
  else{
    $('pres-list').innerHTML=tableOpen(t('log.presence_title'),[t('log.time'),t('dev.id'),t('usr.username'),t('log.event')],760,'','<colgroup><col style="width:22%"><col style="width:24%"><col style="width:24%"><col style="width:30%"></colgroup>')+
    j.items.map(x=>'<tr><td class="trunc" title="'+esc(fmtTime(x.ts))+'">'+fmtTime(x.ts)+'</td><td class="trunc" title="'+esc(x.device_id)+'">'+esc(x.device_id)+'</td><td class="trunc" title="'+esc(x.username||'')+'">'+(x.username?esc(x.username):'<span class=muted>'+t('dev.unbound')+'</span>')+'</td><td>'+(x.event==='online'?'<span class="pill on">'+t('dev.online')+'</span>':'<span class="pill off">'+t('dev.offline')+'</span>')+'</td></tr>').join('')+TABLE_CLOSE;
  }
  const pages=Math.max(1,Math.ceil(j.total/50));
  $('pres-pager').innerHTML=(PRES_PAGE>1?'<button class="ghost" onclick="loadPresence('+(PRES_PAGE-1)+')">'+t('aud.prev')+'</button> ':'')+'<span class="muted">'+PRES_PAGE+' / '+pages+' · '+j.total+'</span>'+(PRES_PAGE<pages?' <button class="ghost" onclick="loadPresence('+(PRES_PAGE+1)+')">'+t('aud.next')+'</button>':'');
}
$('pres-search').onclick=()=>loadPresence(1);
$('pres-refresh').onclick=()=>loadPresence(PRES_PAGE);
$('log-search').onclick=()=>loadOpLog(1);
$('log-refresh').onclick=()=>loadOpLog(LOG_PAGE);
$('log-clear').onclick=async()=>{
  if(!ME||!ME.is_admin){showToast(t('lock.admin_only'),'err');return;}
  if(!(await openConfirm(t('log.clear_confirm'),t('log.clear'),true)))return;
  const j=await api('/api/admin/op-log',{method:'DELETE'});
  if(j.ok)loadOpLog(1); else showToast(j.error||t('app.op_failed'),'err');
};
document.querySelectorAll('[data-srvlog]').forEach(b=>b.onclick=async()=>{
  const lines=$('srvlog-lines').value;
  const view=$('srvlog-view');
  view.textContent=t('app.loading');
  try{
    const j=await api('/api/admin/server-log?name='+b.dataset.srvlog+'&lines='+lines);
    view.textContent=j.ok?(j.content||t('log.empty')):(j.error||t('app.failed'));
  }catch(e){ if(e.message!=='unauth')view.textContent=t('app.network_err'); }
});
async function loadLocks(){
  if(!ME||!ME.is_admin){$('locks-card').style.display='none';return;}
  let j; try{ j=await api('/api/admin/locks'); }catch(e){ if(e.message!=='unauth')loadFail($('locks-list'),'loadLocks'); return; }
  if(!j.ok){ loadFail($('locks-list'),'loadLocks',j.error); return; }
  const rows=[];
  (j.ips||[]).forEach(x=>rows.push({kind:'ip',key:x.key,until:x.locked_until,level:x.level}));
  (j.accounts||[]).forEach(x=>rows.push({kind:'account',key:x.key,until:x.locked_until,level:x.level}));
  if(!rows.length){ $('locks-list').innerHTML='<p class="muted">'+t('lock.empty')+'</p>'; return; }
  window.__LOCKS=rows;
  $('locks-list').innerHTML=tableOpen(t('lock.title'),[t('lock.kind'),t('lock.key'),t('lock.until'),t('lock.level'),t('usr.actions')],680,'','<colgroup><col style="width:12%"><col style="width:30%"><col style="width:24%"><col style="width:10%"><col style="width:24%"></colgroup>')+
  rows.map((x,i)=>'<tr><td>'+(x.kind==='ip'?t('lock.kind_ip'):t('lock.kind_account'))+'</td><td class="trunc" title="'+esc(x.key)+'">'+esc(x.key)+'</td><td class="trunc" title="'+esc(fmtTime(x.until))+'">'+fmtTime(x.until)+'</td><td>'+x.level+'</td><td><button class="ghost" onclick="unlockLock('+i+')">'+t('lock.unlock')+'</button></td></tr>').join('')+TABLE_CLOSE;
}
async function unlockLock(i){
  if(!ME||!ME.is_admin){showToast(t('lock.admin_only'),'err');return;}
  const x=window.__LOCKS[i]; if(!x)return;
  const j=await api('/api/admin/locks/unlock',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({kind:x.kind,key:x.key})});
  if(j.ok)loadLocks(); else showToast(j.error||t('app.op_failed'),'err');
}

async function loadOverview(){
  if(!ME.is_admin)return;
  let j; try{ j=await api('/api/admin/overview'); }catch(e){ if(e.message!=='unauth')$('ov-err').textContent=t('ov.load_fail'); return; }
  if(!j.ok){ $('ov-err').textContent=t('ov.load_fail2')+(j.error||t('app.unknown_err')); return; }
  $('ov-err').textContent='';
  $('stat-users').textContent=j.users; $('stat-peers').textContent=j.peers; if(DEV_CACHE)renderDevStat(); else $('stat-devices').textContent=j.devices;
  loadLinkCheck();
}
async function loadLinkCheck(){
  let j; try{ j=await api('/api/admin/link-check'); }catch(e){ return; }
  if(!j.ok)return;
  const lines=[];
  lines.push(j.relays?t('link.relays').replace('{o}',j.relays_online).replace('{t}',j.relays):t('link.no_relay'));
  if(j.hbbr_down)lines.push(t('link.hbbr_down').replace('{n}',j.hbbr_down));
  lines.push(j.rotation?t('link.rotation').replace('{n}',j.rotation):t('link.rotation_empty'));
  lines.push(t('link.devices').replace('{o}',j.devices_online).replace('{t}',j.devices));
  lines.push(t('link.relayed').replace('{n}',j.relayed_devices));
  if(j.devices>0&&j.relayed_devices*2>j.devices)lines.push(t('link.all_relayed'));
  $('link-body').innerHTML=lines.map(l=>'<p class="muted" style="margin:4px 0">'+esc(l)+'</p>').join('');
}
async function loadDevices(){
  let j; try{ j=await api('/api/devices'); }catch(e){ if(e.message!=='unauth')loadFail($('dev-list'),'loadDevices'); return; }
  if(!j.ok){ loadFail($('dev-list'),'loadDevices',j.error); return; }
  DEV_CACHE=j; DEV_LAST_LOAD=Date.now();
  const st=$('dev-stale'); if(st)st.hidden=true;
  $('dev-updated').textContent=t('dev.updated')+fmtClock(new Date());
  renderDevices();
  renderDevStat();
  renderRelays(j.relays||[]);
  if(ME&&ME.is_admin)loadRelayLinks();
}
function goSection(s){if(location.hash==='#/'+s)routeFromHash();else location.hash='#/'+s;}
$('stat-card-users').onclick=()=>goSection('users');
$('stat-card-devices').onclick=()=>{DEV_FILTER='online';document.querySelectorAll('[data-devfilter]').forEach(x=>x.classList.toggle('active',x.dataset.devfilter==='online'));goSection('devices');};
$('stat-card-peers').onclick=()=>goSection('logs');
document.querySelectorAll('.stat-card').forEach(c=>c.addEventListener('keydown',e=>{if(e.key==='Enter'||e.key===' '){e.preventDefault();c.click();}}));
let AUDIT_PAGE=1;
function fmtDur(sec){
  if(sec==null||isNaN(sec))return '-';
  sec=Math.max(0,Math.round(sec));
  const h=Math.floor(sec/3600),m=Math.floor(sec%3600/60),s=sec%60;
  if(h)return h+'h '+m+'m';
  if(m)return m+'m '+s+'s';
  return s+'s';
}
function whoCell(id,name,username){
  const main=esc(name||id||'-');
  const sub=[id,username].filter(Boolean).map(esc).join(' · ');
  return main+(sub&&sub!==main?'<br><span class="muted">'+sub+'</span>':'');
}
function auditFilterQS(page){
  const q=$('aud-q').value.trim(), days=$('aud-days').value;
  const from=$('aud-from').value, to=$('aud-to').value;
  let qs='q='+encodeURIComponent(q)+'&days='+encodeURIComponent(days)+'&page='+page+'&per_page=20';
  // Plain calendar dates, sent as-is: the server attaches its local
  // zone (see audit_date_span). Either end may be empty (open).
  if(from)qs+='&from='+encodeURIComponent(from);
  if(to)qs+='&to='+encodeURIComponent(to);
  return qs;
}
let AUDIT_TAB='conn', AUDITF_PAGE=1, AUDITA_PAGE=1;
function loadAuditCurrent(page){
  if(AUDIT_TAB==='file')loadAuditFiles(page==null?AUDITF_PAGE:page);
  else if(AUDIT_TAB==='alarm')loadAuditAlarms(page==null?AUDITA_PAGE:page);
  else loadAudit(page==null?AUDIT_PAGE:page);
}
function setAuditTab(tab){
  AUDIT_TAB=tab;
  document.querySelectorAll('[data-atab]').forEach(b=>b.classList.toggle('active',b.dataset.atab===tab));
  $('aud-list').style.display=tab==='conn'?'':'none';
  $('aud-pager').style.display=tab==='conn'?'':'none';
  $('aud-list-file').style.display=tab==='file'?'':'none';
  $('aud-pager-file').style.display=tab==='file'?'':'none';
  $('aud-list-alarm').style.display=tab==='alarm'?'':'none';
  $('aud-pager-alarm').style.display=tab==='alarm'?'':'none';
  loadAuditCurrent(1);
}
document.querySelectorAll('[data-atab]').forEach(b=>b.onclick=()=>setAuditTab(b.dataset.atab));
function auditPager(el,page,total,perPage,fn){
  const pages=Math.max(1,Math.ceil(total/perPage));
  el.innerHTML='<button class="ghost" data-pg="prev"'+(page<=1?' disabled':'')+'>'+t('aud.prev')+'</button> <span class="muted">'+t('aud.page').replace('{p}',page).replace('{n}',pages).replace('{t}',total)+'</span> <button class="ghost" data-pg="next"'+(page>=pages?' disabled':'')+'>'+t('aud.next')+'</button>';
  el.querySelector('[data-pg="prev"]').onclick=()=>fn(page-1);
  el.querySelector('[data-pg="next"]').onclick=()=>fn(page+1);
}
async function loadAuditFiles(page){
  AUDITF_PAGE=Math.max(1,page||1);
  let j; try{ j=await api('/api/audit/files?'+auditFilterQS(AUDITF_PAGE)); }catch(e){ if(e.message!=='unauth')loadFail($('aud-list-file'),'loadAuditFiles'); return; }
  if(!j.ok){ loadFail($('aud-list-file'),'loadAuditFiles',j.error); return; }
  if(!j.records.length){$('aud-list-file').innerHTML='<p class="muted">'+t('aud.empty')+'</p>';}
  else{$('aud-list-file').innerHTML=tableOpen(t('aud.tab_file'),[t('aud.col_time'),t('aud.col_controlled'),t('aud.col_controller'),t('audf.col_dir'),t('audf.col_path'),t('audf.col_files')],780,'','<colgroup><col style="width:16%"><col style="width:17%"><col style="width:17%"><col style="width:8%"><col style="width:20%"><col style="width:22%"></colgroup>')+
    j.records.map(r=>{
      const fnames=(r.files||[]).map(f=>esc(f[0]||'')+(f[1]?' ('+esc(String(f[1]))+')':'')).join(', ');
      return `<tr><td class="trunc" title="${esc(fmtTime(r.received_at))}">${fmtTime(r.received_at)}</td><td>${whoCell(r.device_id,r.hostname,r.username)}</td><td>${whoCell(r.peer_id,r.peer_name,r.peer_username)}</td><td>${r.typ===0?t('audf.send'):r.typ===1?t('audf.recv'):r.typ}</td><td class="trunc" title="${esc(r.path||'-')}">${esc(r.path||'-')}</td><td class="trunc" title="${esc(fnames)}"><span class="muted">${r.num}</span>${fnames?' · '+fnames:''}</td></tr>`;
    }).join('')+TABLE_CLOSE;}
  auditPager($('aud-pager-file'),AUDITF_PAGE,j.total,j.per_page,loadAuditFiles);
}
function alarmTypeName(typ){const k='auda.t'+typ;const s=t(k);return s===k?t('auda.other')+' ('+typ+')':s;}
async function loadAuditAlarms(page){
  AUDITA_PAGE=Math.max(1,page||1);
  let j; try{ j=await api('/api/audit/alarms?'+auditFilterQS(AUDITA_PAGE)); }catch(e){ if(e.message!=='unauth')loadFail($('aud-list-alarm'),'loadAuditAlarms'); return; }
  if(!j.ok){ loadFail($('aud-list-alarm'),'loadAuditAlarms',j.error); return; }
  if(!j.records.length){$('aud-list-alarm').innerHTML='<p class="muted">'+t('aud.empty')+'</p>';}
  else{$('aud-list-alarm').innerHTML=tableOpen(t('aud.tab_alarm'),[t('aud.col_time'),t('aud.col_controlled'),t('auda.col_type'),t('auda.col_source'),t('auda.col_detail')],780,'','<colgroup><col style="width:16%"><col style="width:18%"><col style="width:18%"><col style="width:20%"><col style="width:28%"></colgroup>')+
    j.records.map(r=>{
      const info=r.info||{};
      const detail=info.message||info.conn_type||'';
      const raw=JSON.stringify(info);
      return `<tr><td class="trunc" title="${esc(fmtTime(r.received_at))}">${fmtTime(r.received_at)}</td><td>${whoCell(r.device_id,r.hostname,r.username)}</td><td>${esc(alarmTypeName(r.typ))}</td><td>${whoCell(r.peer_id,r.peer_name,r.peer_username)}${r.ip?'<br><span class="muted">'+esc(r.ip)+'</span>':''}</td><td class="trunc" title="${esc(raw)}">${detail?esc(detail):'<span class="muted">'+esc(raw)+'</span>'}</td></tr>`;
    }).join('')+TABLE_CLOSE;}
  auditPager($('aud-pager-alarm'),AUDITA_PAGE,j.total,j.per_page,loadAuditAlarms);
}
async function exportAudit(){
  const q=$('aud-q').value.trim(), days=$('aud-days').value;
  const from=$('aud-from').value, to=$('aud-to').value;
  let url='/api/audit/export?type='+AUDIT_TAB+'&q='+encodeURIComponent(q)+'&days='+encodeURIComponent(days);
  if(from)url+='&from='+encodeURIComponent(from);
  if(to)url+='&to='+encodeURIComponent(to);
  let r; try{ r=await fetch(url); }catch(e){ showToast(t('app.network_err'),'err'); return; }
  if(!r.ok){ let msg=t('app.op_failed'); try{ const j=await r.json(); if(j.error)msg=j.error; }catch(e){} showToast(msg,'err'); return; }
  const blob=await r.blob();
  const cd=r.headers.get('Content-Disposition')||'';
  const m=cd.match(/filename="([^"]+)"/);
  const a=document.createElement('a');
  a.href=URL.createObjectURL(blob);
  a.download=m?m[1]:'audit-'+AUDIT_TAB+'.csv';
  document.body.appendChild(a); a.click(); a.remove();
  setTimeout(()=>URL.revokeObjectURL(a.href),4000);
}
$('aud-export').onclick=exportAudit;
async function disconnectSession(deviceId,connId){
  if(!(await openConfirm(t('aud.disconnect_confirm'),t('aud.disconnect'),true)))return;
  const j=await api('/api/audit/disconnect',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({device_id:deviceId,conn_id:connId})});
  if(j.ok){ showToast(t('aud.disconnect_sent'),'ok'); loadAudit(AUDIT_PAGE); } else showToast(j.error||t('app.op_failed'),'err');
}
async function loadAudit(page){
  AUDIT_PAGE=Math.max(1,page||1);
  let url='/api/audit/sessions?'+auditFilterQS(AUDIT_PAGE);
  let j; try{ j=await api(url); }catch(e){ if(e.message!=='unauth')loadFail($('aud-list'),'loadAudit'); return; }
  if(!j.ok){ loadFail($('aud-list'),'loadAudit',j.error); return; }
  if(!j.sessions.length){$('aud-list').innerHTML='<p class="muted">'+t('aud.empty')+'</p>';}
  else{$('aud-list').innerHTML=tableOpen(t('aud.title'),[t('aud.col_started'),t('aud.col_controller'),t('aud.col_controlled'),t('aud.col_ip'),t('aud.col_relay'),t('aud.col_relay_server'),t('aud.col_duration'),t('aud.col_status')],860,'','<colgroup><col style="width:16%"><col style="width:16%"><col style="width:16%"><col style="width:11%"><col style="width:8%"><col style="width:15%"><col style="width:8%"><col style="width:10%"></colgroup>')+
    j.sessions.map(s=>{
      const open=s.ended_at==null;
      const dur=open?fmtDur(Date.now()/1000-s.started_at):fmtDur(s.duration_sec);
      const relay=s.relayed===true?t('aud.relayed'):s.relayed===false?t('aud.direct'):t('aud.unknown');
      const closedMark=s.closed_by==='stale'?' <span class="muted">'+t('aud.closed_stale')+'</span>':s.closed_by==='offline'?' <span class="muted">'+t('aud.closed_offline')+'</span>':'';
      const statusCell=open?'<span class="pill on">'+t('aud.open')+'</span> <button class="ghost" data-disc-did="'+esc(s.device_id)+'" data-disc-cid="'+s.conn_id+'">'+t('aud.disconnect')+'</button>':'<span class="pill off">'+t('aud.closed')+'</span>'+closedMark;
      return `<tr><td class="trunc" title="${esc(fmtTime(s.started_at))}">${fmtTime(s.started_at)}</td><td>${whoCell(s.controller_id,s.controller_name,s.controller_username)}</td><td>${whoCell(s.device_id,s.controlled_hostname,s.controlled_username)}</td><td class="trunc" title="${esc(s.controller_ip||'-')}">${esc(s.controller_ip||'-')}</td><td>${relay}</td><td class="trunc" title="${esc(s.relay_server||'—')}">${esc(s.relay_server||'—')}</td><td class="nowrap">${dur}</td><td>${statusCell}</td></tr>`;
    }).join('')+TABLE_CLOSE;}
  const pages=Math.max(1,Math.ceil(j.total/j.per_page));
  $('aud-pager').innerHTML='<button class="ghost" id="aud-prev"'+(AUDIT_PAGE<=1?' disabled':'')+'>'+t('aud.prev')+'</button> <span class="muted">'+t('aud.page').replace('{p}',AUDIT_PAGE).replace('{n}',pages).replace('{t}',j.total)+'</span> <button class="ghost" id="aud-next"'+(AUDIT_PAGE>=pages?' disabled':'')+'>'+t('aud.next')+'</button>';
  document.querySelectorAll('#aud-list [data-disc-did]').forEach(b=>{b.onclick=()=>disconnectSession(b.dataset.discDid,+b.dataset.discCid);});
  $('aud-prev').onclick=()=>loadAudit(AUDIT_PAGE-1);
  $('aud-next').onclick=()=>loadAudit(AUDIT_PAGE+1);
}
$('aud-search').onclick=()=>loadAuditCurrent(1);
$('aud-days').onchange=()=>loadAuditCurrent(1);
// A set date overrides the relative days window, so the days
// selector is disabled while either date is set; clearing both
// dates restores it (and the next search uses days again).
function syncAuditRange(){
  $('aud-days').disabled=!!($('aud-from').value||$('aud-to').value);
}
$('aud-from').addEventListener('input',syncAuditRange);
$('aud-from').addEventListener('change',syncAuditRange);
$('aud-to').addEventListener('input',syncAuditRange);
$('aud-to').addEventListener('change',syncAuditRange);
syncAuditRange();
$('aud-refresh').onclick=()=>loadAuditCurrent();
$('aud-q').addEventListener('keydown',e=>{if(e.key==='Enter')loadAuditCurrent(1);});
let RELAYS=[];
function renderRelays(relays){
  if(!ME||!ME.is_admin)return;
  RELAYS=relays;
  const el=$('relay-list'); if(!el)return;
  if(!relays.length){el.innerHTML='<p class="muted">'+t('relay.empty')+'</p>';return;}
  el.innerHTML=tableOpen(t('relay.title'),[t('relay.node'),t('relay.status'),t('relay.address'),t('relay.port'),t('relay.sessions'),t('relay.throughput'),t('relay.last_hb')],760,'','<colgroup><col style="width:17%"><col style="width:10%"><col style="width:22%"><col style="width:9%"><col style="width:10%"><col style="width:13%"><col style="width:19%"></colgroup>')+
    relays.map(r=>`<tr><td><a href="javascript:void(0)" onclick="showRelay(${r.id})">${esc(r.name)}</a><span class="badge">${t('relay.badge')}</span></td><td>${r.online?'<span class="pill on">'+t('relay.online')+'</span>':'<span class="pill off">'+t('relay.offline')+'</span>'}</td><td class="trunc" title="${esc(r.address||r.public_ip||r.last_ip||'')}">${esc(r.address||r.public_ip||r.last_ip||'')}</td><td>${r.listen_port||'-'}</td><td>${r.sessions}</td><td>${r.total_kbps} kb/s</td><td class="trunc" title="${r.last_heartbeat?esc(fmtTime(r.last_heartbeat)):t('relay.never')}">${r.last_heartbeat?fmtTime(r.last_heartbeat):t('relay.never')}</td></tr>`).join('')+TABLE_CLOSE;
}
async function loadRelayLinks(){
  let j; try{ j=await api('/api/admin/relays/reg-tokens'); }catch(e){ if(e.message!=='unauth')$('relay-links').innerHTML='<p class="err">'+t('relay.load_fail')+'</p>'; return; }
  if(!j.ok){ $('relay-links').innerHTML='<p class="err">'+esc(j.error||t('relay.load_fail'))+'</p>'; return; }
  const open=j.tokens.filter(x=>!x.used_at);
  if(!open.length){$('relay-links').innerHTML='<p class="muted">'+t('relay.links_empty')+'</p>';return;}
  $('relay-links').innerHTML=tableOpen(t('relay.links_title'),[t('relay.label'),t('relay.links_created'),t('relay.links_expires'),''],560,'','<colgroup><col style="width:30%"><col style="width:25%"><col style="width:25%"><col style="width:20%"></colgroup>')+
    open.map(x=>`<tr><td class="trunc" title="${esc(x.label||x.token_id.slice(0,8))}">${esc(x.label||x.token_id.slice(0,8))}</td><td class="trunc" title="${esc(fmtTime(x.created_at))}">${fmtTime(x.created_at)}</td><td class="trunc" title="${esc(fmtTime(x.expires_at))}">${fmtTime(x.expires_at)}</td><td><button class="danger" onclick="relayRevokeLink('${esc(x.token_id)}')">${t('relay.links_revoke')}</button></td></tr>`).join('')+TABLE_CLOSE;
}
async function relayRevokeLink(tokenId){
  if(!(await openConfirm(t('relay.links_revoke_confirm'),t('relay.links_revoke'),true)))return;
  const j=await api('/api/admin/relays/reg-tokens/'+encodeURIComponent(tokenId),{method:'DELETE'});
  if(j.ok)loadRelayLinks(); else showToast(j.error||t('app.op_failed'),'err');
}
$('relay-gen').onclick=async()=>{
  const btn=$('relay-gen'); if(btn.disabled)return; btn.disabled=true;
  try{
    const hours=parseInt($('relay-hours').value,10)||24;
    const j=await api('/api/admin/relays/reg-token',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({label:$('relay-label').value,expires_hours:Math.max(1,Math.min(168,hours))})});
    if(j.ok){
      $('relay-err').textContent='';
      const cmd='relay-agent register --link '+j.link;
      $('relay-new').innerHTML='<p class="ok">'+t('relay.link_once')+'</p><div class="dl" style="margin-top:6px"><input readonly value="'+esc(j.link)+'"><button class="ghost" onclick="copyText(this.closest(\'.dl\').querySelector(\'input\').value,this)">'+t('app.copy')+'</button></div><p class="muted">'+t('relay.link_expires')+fmtTime(j.expires_at)+'</p><p class="muted">'+t('relay.cmd_label')+'</p><div class="dl"><input readonly value="'+esc(cmd)+'"><button class="ghost" onclick="copyText(this.closest(\'.dl\').querySelector(\'input\').value,this)">'+t('app.copy')+'</button></div><p><button class="ghost" id="relay-ai-copy">'+t('relay.ai_prompt')+'</button></p>';
      $('relay-ai-copy').onclick=e=>copyText(t('relay.ai_text').replace('{cmd}',cmd),e.target);
      loadRelayLinks();
    }else{$('relay-err').textContent=j.error||t('relay.gen_fail');}
  }catch(e){ if(e.message!=='unauth')$('relay-err').textContent=t('app.network_err'); }
  btn.disabled=false;
};
let RELAY_DETAIL_ID=null;
let RELAY_DETAIL_NAME='';
async function showRelay(id){
  let j; try{ j=await api('/api/admin/relays/'+id); }catch(e){ if(e.message!=='unauth')showToast(t('relay.load_fail'),'err'); return; }
  if(!j.ok){ showToast(j.error||t('relay.load_fail'),'err'); if(location.hash==='#/relays/relay-'+id)location.hash='#/relays'; return; }
  const active=document.querySelector('nav button.active');
  if(!active||active.dataset.s!=='relays')return;
  RELAY_DETAIL_ID=id;
  const h='#/relays/relay-'+id;
  if(location.hash!==h)location.hash=h;
  RELAY_DETAIL_NAME=j.node.name||'';
  const n=j.node, cfg=n.config||{};
  const lim=v=>(v==null?'':v);
  $('relay-detail').innerHTML='<p><button class="ghost" onclick="backRelay()">'+t('relay.detail_back')+'</button></p>'+
    '<h2>'+esc(n.name)+'<span class="badge">'+t('relay.badge')+'</span></h2>'+
    '<div class="table-wrapper" tabindex="0" role="region" aria-label="'+esc(n.name||t('relay.title'))+'"><table class="kv" style="min-width:360px"><colgroup><col style="width:30%"><col style="width:70%"></colgroup><tbody>'+
    '<tr><th>'+t('relay.status')+'</th><td>'+(n.online?'<span class="ok">'+t('relay.online')+'</span>':'<span class="muted">'+t('relay.offline')+'</span>')+'</td></tr>'+
    '<tr><th>'+t('relay.address')+'</th><td>'+esc(n.address||n.public_ip||n.last_ip||t('relay.unknown_time'))+'</td></tr>'+
    '<tr><th>'+t('relay.rotation')+'</th><td>'+(n.in_rotation?'<span class="ok">'+t('relay.rotation_in')+'</span>':'<span class="muted">'+t('relay.rotation_out')+'</span>')+'</td></tr>'+
    '<tr><th>'+t('relay.port')+'</th><td>'+(n.listen_port||'-')+'</td></tr>'+
    '<tr><th>'+t('relay.last_ip')+'</th><td>'+esc(n.last_ip||t('relay.unknown_time'))+'</td></tr>'+
    '<tr><th>'+t('relay.agent_ver')+'</th><td>'+esc(n.agent_version||t('relay.unknown_time'))+'</td></tr>'+
    '<tr><th>'+t('relay.hbbr_ver')+'</th><td>'+esc(n.hbbr_version||t('relay.unknown_time'))+'</td></tr>'+
    '<tr><th>'+t('relay.hbbr_running')+'</th><td>'+(n.hbbr_running?'<span class="ok">'+t('relay.hbbr_running')+'</span>':'<span class="muted">'+t('relay.hbbr_down')+'</span>')+'</td></tr>'+
    '<tr><th>'+t('relay.started_at')+'</th><td>'+(n.hbbr_started_at?fmtTime(n.hbbr_started_at):t('relay.unknown_time'))+'</td></tr>'+
    '<tr><th>'+t('relay.last_hb')+'</th><td>'+(n.last_heartbeat?fmtTime(n.last_heartbeat):t('relay.never'))+'</td></tr>'+
    '<tr><th>'+t('relay.sessions')+'</th><td>'+n.sessions+'</td></tr>'+
    '<tr><th>'+t('relay.throughput')+'</th><td>'+n.total_kbps+' kb/s</td></tr>'+
    '<tr><th>'+t('relay.key_done')+'</th><td>'+(n.key_delivered?'<span class="ok">'+t('relay.key_done')+'</span>':'<span class="muted">'+t('relay.key_pending')+'</span>')+'</td></tr>'+
    '<tr><th>'+t('relay.cfg_ver')+'</th><td>'+n.applied_version+' / '+n.config_version+'</td></tr>'+
    '<tr><th>'+t('relay.pending_cmd')+'</th><td>'+esc(n.pending_command||'-')+'</td></tr></tbody></table></div>'+
    '<h2 style="margin-top:20px">'+t('relay.cfg_title')+'</h2>'+
    '<p class="muted">'+t('relay.port_change_note')+'</p><div class="err" id="relay-cfg-err"></div><div class="ok" id="relay-cfg-ok"></div>'+
    '<label>'+t('relay.port')+'</label><input id="rcfg-port" type="number" value="'+(cfg.port||21117)+'">'+
    '<label>'+t('relay.limit_speed')+'</label><input id="rcfg-ls" type="number" step="any" min="0" value="'+lim(cfg.limit_speed)+'" placeholder="'+t('relay.default_hint')+'">'+
    '<label>'+t('relay.limit_total')+'</label><input id="rcfg-tb" type="number" step="any" min="0" value="'+lim(cfg.total_bandwidth)+'" placeholder="'+t('relay.default_hint')+'">'+
    '<label>'+t('relay.limit_single')+'</label><input id="rcfg-sb" type="number" step="any" min="0" value="'+lim(cfg.single_bandwidth)+'" placeholder="'+t('relay.default_hint')+'">'+
    '<p><button id="rcfg-push" onclick="relayPushCfg('+n.id+')">'+t('relay.push')+'</button> '+
    '<button class="ghost" aria-pressed="'+(n.in_rotation?'true':'false')+'" onclick="relayToggleRotation('+n.id+','+(n.in_rotation?'true':'false')+')">'+t(n.in_rotation?'relay.rotation_remove':'relay.rotation_add')+'</button> '+
    '<button class="ghost" onclick="relayRestart('+n.id+')">'+t('relay.restart')+'</button> '+
    '<button class="danger" onclick="relayDelete('+n.id+')">'+t('relay.delete')+'</button></p>';
  $('relay-detail-card').style.display='';
  $('relay-detail-card').scrollIntoView({behavior:'smooth'});
}
function closeRelayDetail(){ RELAY_DETAIL_ID=null; RELAY_DETAIL_NAME=''; $('relay-detail-card').style.display='none'; }
function backRelay(){ closeRelayDetail(); if(location.hash!== '#/relays')location.hash='#/relays'; }
async function relayPushCfg(id){
  const btn=$('rcfg-push'); if(btn.disabled)return; btn.disabled=true;
  const num=v=>{const s=String(v).trim(); if(!s)return null; const n=parseFloat(s); return isNaN(n)?null:n;};
  try{
    const j=await api('/api/admin/relays/'+id+'/config',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({port:parseInt($('rcfg-port').value,10),limit_speed:num($('rcfg-ls').value),total_bandwidth:num($('rcfg-tb').value),single_bandwidth:num($('rcfg-sb').value)})});
    if(j.ok){$('relay-cfg-err').textContent='';$('relay-cfg-ok').textContent=t('relay.push_ok');showRelay(id);}else{$('relay-cfg-ok').textContent='';$('relay-cfg-err').textContent=j.error||t('relay.push_fail');}
  }catch(e){ if(e.message!=='unauth')$('relay-cfg-err').textContent=t('app.network_err'); }
  btn.disabled=false;
}
async function relayRestart(id){
  if(!(await openConfirm(t('relay.restart_confirm'),t('relay.restart'),true)))return;
  const j=await api('/api/admin/relays/'+id+'/restart',{method:'POST'});
  if(j.ok){showToast(t('relay.restart_ok'),'ok');showRelay(id);}else showToast(j.error||t('app.op_failed'),'err');
}
async function relayToggleRotation(id,inRotation){
  const j=await api('/api/admin/relays/'+id+'/rotation',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({in_rotation:!inRotation})});
  if(j.ok){if(!j.live_updated)showToast(t('relay.rotation_restart_hint'));showRelay(id);}else showToast(j.error||t('app.op_failed'),'err');
}
async function relayDelete(id){
  if(!(await openConfirm(t('relay.delete_confirm').replace('{n}',RELAY_DETAIL_NAME),t('relay.delete'),true)))return;
  const j=await api('/api/admin/relays/'+id,{method:'DELETE'});
  if(j.ok){if(j.rotation_warning)showToast(j.rotation_warning);backRelay();loadDevices();}else showToast(j.error||t('app.op_failed'),'err');
}
let USERS=[];
async function loadUsers(){
  let j; try{ j=await api('/api/admin/users'); }catch(e){ if(e.message!=='unauth')loadFail($('user-list'),'loadUsers'); return; }
  if(!j.ok){ loadFail($('user-list'),'loadUsers',j.error); return; }
  USERS=j.users;
  $('user-list').innerHTML=tableOpen(t('usr.title'),[t('usr.username'),t('usr.role'),t('usr.status'),t('usr.created'),t('usr.actions')],720,'','<colgroup><col style="width:18%"><col style="width:10%"><col style="width:10%"><col style="width:20%"><col style="width:42%"></colgroup>')+
    j.users.map((u,i)=>`<tr><td class="trunc" title="${esc(u.username)}">${avatarHtml(u.avatar,26)} ${esc(u.username)}</td><td>${u.is_admin?t('usr.admin'):t('usr.regular')}</td><td>${u.disabled?t('usr.disabled'):t('usr.active')}</td><td class="trunc" title="${esc(fmtTime(u.created_at))}">${fmtTime(u.created_at)}</td>
    <td><button class="ghost" onclick="uact(USERS[${i}].username,'${u.disabled?'enable':'disable'}')">${u.disabled?t('usr.enable'):t('usr.disable')}</button>
    <button class="ghost" onclick="uact(USERS[${i}].username,'${u.is_admin?'unadmin':'admin'}')">${u.is_admin?t('usr.unadmin'):t('usr.make_admin')}</button>
    <button class="ghost" onclick="upwd(USERS[${i}].username)">${t('usr.reset_pwd')}</button>
    ${u.mfa_enabled?`<button class="ghost" onclick="uact(USERS[${i}].username,'mfa_reset')">${t('mfa.reset')}</button>`:''}
    <button class="danger" onclick="uact(USERS[${i}].username,'delete')">${t('app.delete')}</button></td></tr>`).join('')+TABLE_CLOSE;
}
async function uact(name,act){
  if(act==='delete'&&!(await openConfirm(t('usr.delete_confirm').replace('{n}',name),t('app.delete'),true)))return;
  if(act==='mfa_reset'&&!(await openConfirm(t('mfa.reset_confirm').replace('{n}',name),t('mfa.reset'),true)))return;
  if(act==='disable'&&!(await openConfirm(t('usr.disable_confirm').replace('{n}',name),t('usr.disable'),true)))return;
  if(act==='admin'&&!(await openConfirm(t('usr.admin_confirm').replace('{n}',name),t('usr.make_admin'),true)))return;
  if(act==='unadmin'&&!(await openConfirm(t('usr.unadmin_confirm').replace('{n}',name),t('usr.unadmin'),true)))return;
  const j=await api('/api/admin/users/'+encodeURIComponent(name)+'/'+act,{method:'POST'}); if(j.ok)loadUsers(); else showToast(j.error||t('app.op_failed'),'err');
}
async function upwd(name){
  const pw=await openPwdDialog(name); if(!pw)return;
  const j=await api('/api/admin/users/'+encodeURIComponent(name)+'/password',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({password:pw})});
  if(j.ok)showToast(t('usr.pwd_reset'),'ok'); else showToast(j.error||t('app.failed'),'err');
}
$('usr-new-toggle').onclick=()=>{
  const f=$('usr-new-form');
  const show=f.style.display==='none';
  f.style.display=show?'':'none';
  if(show)$('usr-new-name').focus();
};
$('usr-new-cancel').onclick=()=>{
  $('usr-new-name').value='';$('usr-new-pass').value='';
  $('usr-new-err').textContent='';$('usr-new-ok').textContent='';
  $('usr-new-form').style.display='none';
};
$('usr-new-btn').onclick=async()=>{
  const btn=$('usr-new-btn'); if(btn.disabled)return; btn.disabled=true;
  $('usr-new-err').textContent='';$('usr-new-ok').textContent='';
  try{
    const j=await api('/api/admin/users',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({username:$('usr-new-name').value,password:$('usr-new-pass').value})});
    if(j.ok){$('usr-new-name').value='';$('usr-new-pass').value='';$('usr-new-ok').textContent=t('usr.created_ok');loadUsers();}else{$('usr-new-err').textContent=j.error||t('app.failed');}
  }catch(e){ if(e.message!=='unauth')$('usr-new-err').textContent=t('app.network_err'); }
  btn.disabled=false;
};
let TOKENS=[];
async function loadTokens(){
  let j; try{ j=await api('/api/tokens'); }catch(e){ if(e.message!=='unauth')loadFail($('tok-list'),'loadTokens'); return; }
  if(!j.ok){ loadFail($('tok-list'),'loadTokens',j.error); return; }
  TOKENS=j.tokens;
  $('tok-list').innerHTML=j.tokens.length?tableOpen(t('tok.title'),[t('tok.remark'),t('tok.created'),t('tok.last_used'),''],560,'','<colgroup><col style="width:30%"><col style="width:25%"><col style="width:25%"><col style="width:20%"></colgroup>')+
    j.tokens.map((t,i)=>`<tr><td class="trunc" title="${esc(t.name)}">${esc(t.name)}</td><td class="trunc" title="${esc(fmtTime(t.created_at))}">${fmtTime(t.created_at)}</td><td class="trunc" title="${t.last_used_at?esc(fmtTime(t.last_used_at)):'-'}">${t.last_used_at?fmtTime(t.last_used_at):'-'}</td><td><button class="danger" onclick="tdel(${i})">${window.t('tok.revoke')}</button></td></tr>`).join('')+TABLE_CLOSE:'<p class="muted">'+t('tok.empty')+'</p>';
}
$('tok-create').onclick=async()=>{
  const btn=$('tok-create'); if(btn.disabled)return; btn.disabled=true;
  try{
    const j=await api('/api/tokens',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({})});
    if(j.ok){$('tok-err').textContent='';$('tok-new').innerHTML=t('tok.new_label')+'<div class="dl" style="margin-top:6px"><input readonly id="tok-new-val" value="'+esc(j.token)+'"><button class="ghost" onclick="copyText(document.getElementById(\'tok-new-val\').value,this)">'+t('app.copy')+'</button></div><div style="margin-top:6px"><label for="tok-new-remark">'+t('tok.remark')+'</label><input id="tok-new-remark" placeholder="'+t('tok.remark_ph')+'"></div><div style="margin-top:6px"><button class="ghost" id="tok-save-name" onclick="tren('+j.id+')">'+t('tok.save_remark')+'</button> <button class="ghost" id="tok-close" onclick="document.getElementById(\'tok-new\').innerHTML=\'\'">'+t('app.close')+'</button></div>'; loadTokens();}else{$('tok-err').textContent=j.error||t('app.failed');}
  }catch(e){ if(e.message!=='unauth')$('tok-err').textContent=t('app.network_err'); }
  btn.disabled=false;
};
async function tdel(i){
  const t=TOKENS[i]; if(!t)return;
  if(!(await openConfirm(window.t('tok.revoke_confirm').replace('{n}',t.name),window.t('tok.revoke'),true)))return;
  const j=await api('/api/tokens/'+t.id,{method:'DELETE'}); if(j.ok)loadTokens(); else showToast(j.error||window.t('tok.revoke_failed'),'err');
}
async function tren(id){
  const j=await api('/api/tokens/'+id,{method:'PATCH',headers:{'Content-Type':'application/json'},body:JSON.stringify({name:$('tok-new-remark').value})});
  if(j.ok)loadTokens(); else $('tok-err').textContent=j.error||t('app.failed');
}
let GEN=[];
async function loadGen(){
  let j; try{ j=await api('/api/admin/gen-clients'); }catch(e){ if(e.message!=='unauth')loadFail($('gen-list'),'loadGen'); return; }
  if(!j.ok){ loadFail($('gen-list'),'loadGen',j.error); return; }
  GEN=j.clients;
  $('gen-list').innerHTML=j.clients.length?tableOpen(t('gen.title'),[t('gen.file'),t('gen.remark'),t('gen.by'),t('gen.time'),t('gen.link'),t('usr.actions')],760,'class="gent"','<colgroup><col style="width:21%"><col style="width:9%"><col style="width:9%"><col style="width:17%"><col style="width:28%"><col style="width:16%"></colgroup>')+
    j.clients.map((c,i)=>`<tr><td class="fname">${esc(c.filename)}</td><td class="trunc" title="${esc(c.label||'')}">${esc(c.label||'')}</td><td class="trunc" title="${esc(c.created_by||'')}">${esc(c.created_by||'')}</td><td class="trunc" title="${esc(fmtTime(c.created_at))}">${fmtTime(c.created_at)}</td>
    <td><div class="dl"><input readonly value="${esc(c.download_url)}"><button class="ghost" onclick="copyText(this.closest('.dl').querySelector('input').value,this)">${t('app.copy')}</button><button class="ghost" onclick="window.open(this.closest('.dl').querySelector('input').value,'_blank','noopener,noreferrer')">${t('app.download')}</button></div></td>
    <td class="nowrap"><button class="danger" onclick="gdel(${i})">${t('app.delete')}</button></td></tr>`).join('')+TABLE_CLOSE:'<p class="muted">'+(ME.is_admin?t('gen.empty_admin'):t('gen.empty_user'))+'</p>';
}
async function loadCfg(){
  let j; try{ j=await api('/api/client-config'); }catch(e){ if(e.message!=='unauth')loadFail($('cfg-body'),'loadCfg'); return; }
  if(!j.ok){ loadFail($('cfg-body'),'loadCfg',j.error); return; }
  if(!j.configured){ $('cfg-body').innerHTML='<p class="muted">'+(ME.is_admin?t('cfg.unconfigured_admin'):t('cfg.unconfigured_user'))+'</p>'; return; }
  const row=(label,val)=>'<label>'+label+'</label><div class="dl"><input readonly value="'+esc(val)+'"><button class="ghost" onclick="copyText(this.closest(\'.dl\').querySelector(\'input\').value,this)">'+t('app.copy')+'</button></div>';
  $('cfg-body').innerHTML=row(t('cfg.host'),j.host)+row(t('cfg.relay'),j.relay)+row(t('cfg.api'),j.api)+row(t('cfg.key'),j.key)+'<div class="dl" style="margin-top:8px"><input type="hidden" value="'+esc(j.share)+'"><button onclick="copyText(this.closest(\'.dl\').querySelector(\'input\').value,this)">'+t('cfg.copy_all')+'</button></div><p class="muted">'+t('cfg.copy_hint')+'</p>'+'<div style="margin-top:10px"><canvas id="cfg-qr"></canvas></div><p class="muted">'+t('cfg.qr_hint')+'</p>';
  drawCfgQr('config='+j.share);
}
function drawCfgQr(text){
  const cv=document.getElementById('cfg-qr');if(!cv)return;
  let qr=null;
  for(let tn=1;tn<=40&&!qr;tn++){try{const q=qrcode(tn,'M');q.addData(text);q.make();qr=q;}catch(e){}}
  if(!qr)return;
  const n=qr.getModuleCount(),m=4,cell=3,size=(n+2*m)*cell;
  cv.width=size;cv.height=size;
  const ctx=cv.getContext('2d');if(!ctx)return;
  ctx.fillStyle='#ffffff';ctx.fillRect(0,0,size,size);
  ctx.fillStyle='#000000';
  for(let r=0;r<n;r++)for(let c=0;c<n;c++)if(qr.isDark(r,c))ctx.fillRect((c+m)*cell,(r+m)*cell,cell,cell);
}
let DL_DATA=null;
let DL_MIRROR=false;
try{DL_MIRROR=localStorage.getItem('rdp-dl-mirror')==='1';}catch(e){}
function renderDl(){
  if(!DL_DATA)return;
  const j=DL_DATA;
  if(!j.platforms.length){$('dl-body').innerHTML='<p class="muted">'+t('dl.empty')+'</p>';return;}
  const row=p=>{
    let href=p.url, label=t('dl.official');
    if(p.id==='ios'){label=t('dl.appstore');}
    else if(DL_MIRROR&&p.mirrors&&p.mirrors.length){href=p.mirrors[0];label=t('dl.mirror_link');}
    return '<tr><td>'+esc(curLang()==='en'?(p.name_en||p.name):p.name)+'</td><td class="fname">'+esc(p.file||'App Store')+'</td><td class="nowrap"><a href="'+esc(safeHttpUrl(href))+'" target="_blank" rel="noopener noreferrer">'+label+'</a></td></tr>';
  };
  $('dl-body').innerHTML='<p class="muted">'+t('dl.latest')+esc(j.version)+'</p>'+tableOpen(t('dl.title'),[t('dl.platform'),t('dl.file'),t('dl.download')],520,'','<colgroup><col style="width:20%"><col style="width:55%"><col style="width:25%"></colgroup>')+j.platforms.map(row).join('')+TABLE_CLOSE;
}
async function loadDl(){
  let j; try{ j=await api('/api/client-downloads'); }catch(e){ if(e.message!=='unauth')loadFail($('dl-body'),'loadDl'); return; }
  if(!j.ok){ loadFail($('dl-body'),'loadDl',j.error); return; }
  DL_DATA=j; renderDl();
}
$('dl-mirror').checked=DL_MIRROR;
$('dl-mirror').onchange=e=>{DL_MIRROR=e.target.checked;try{localStorage.setItem('rdp-dl-mirror',DL_MIRROR?'1':'0');}catch(_){}renderDl();};
$('gen-btn').onclick=async()=>{
  const btn=$('gen-btn'); if(btn.disabled)return; btn.disabled=true;
  try{
    const j=await api('/api/admin/gen-client',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({label:$('gen-label').value})});
    if(j.ok){$('gen-err').textContent='';loadGen();}else{$('gen-err').textContent=j.error||t('gen.failed');}
  }catch(e){ if(e.message!=='unauth')$('gen-err').textContent=t('app.network_err'); }
  btn.disabled=false;
};
async function gdel(i){
  const c=GEN[i]; if(!c)return;
  if(!(await openConfirm(t('gen.delete_confirm').replace('{n}',(c.label||c.filename)),t('app.delete'),true)))return;
  const j=await api('/api/admin/gen-clients/'+c.id,{method:'DELETE'}); if(j.ok)loadGen(); else showToast(j.error||t('gen.delete_failed'),'err');
}
async function loadSettings(){
  let j; try{ j=await api('/api/admin/settings'); }catch(e){ if(e.message!=='unauth')$('set-err').textContent=t('set.load_fail'); return; }
  if(!j.ok){ $('set-err').textContent=t('set.load_fail2')+(j.error||t('app.unknown_err')); return; }
  $('set-host').value=j.settings.public_host||''; $('set-api').value=j.settings.api_url_override||'';
  $('set-mirror').value=j.settings.github_mirror||'';
  $('set-hide').checked=!!j.settings.hide_server_settings;
  $('set-allowreg').checked=j.settings.allow_register!==false;
  $('set-allowrc').checked=!!j.settings.allow_remote_config;
  $('set-mustlogin').checked=!!j.settings.must_login;
  $('set-mfareq').checked=!!j.settings.mfa_required;
  $('set-lock-strategy').value=j.settings.lock_strategy||'ip_first';
  $('set-lock-ip-en').checked=j.settings.lock_ip_enabled!==false;
  $('set-lock-acct-en').checked=j.settings.lock_account_enabled!==false;
  $('set-lock-ip-max').value=j.settings.lock_ip_max||'';
  $('set-lock-acct-max').value=j.settings.lock_account_max||'';
  $('set-lock-window').value=j.settings.lock_window_secs||'';
  $('set-lock-ip-secs').value=j.settings.lock_ip_secs||'';
  $('set-lock-acct-secs').value=j.settings.lock_account_secs||'';
  $('set-oplog-ret').value=j.settings.op_log_retention_days||'90';
  clearSettingsDirty();
  if(j.ports){let pl=t('set.ports_rendezvous')+j.ports.rendezvous+t('set.ports_nat')+j.ports.nat_test+t('set.ports_ws')+j.ports.ws_rendezvous+t('set.ports_relay')+j.ports.relay+t('set.ports_ws')+j.ports.ws_relay+t('set.ports_api')+j.ports.api; if(j.ports.console){pl+=t('set.ports_console')+j.ports.console_listen;}else{pl+=t('set.ports_same');} if(j.ports.tls){pl+=t('set.ports_tls');} $('ports-line').textContent=pl;}
  $('tpl-status').textContent=j.template_ready?(t('set.tpl_ready')+(j.template_version||'')):t('set.tpl_not_dl');
  pollTpl();
  loadUpdate();
}
async function saveSettings(){
  const btn=$('set-save'); const btnTop=$('set-save-top'); if(btn.disabled)return; btn.disabled=true; if(btnTop)btnTop.disabled=true;
  $('set-ok').textContent=''; $('set-err').textContent='';
  try{
    const numOrUndef=(id)=>{const v=$(id).value.trim();if(v==='')return undefined;const n=parseInt(v,10);return isNaN(n)?undefined:n;};
    const j=await api('/api/admin/settings',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({public_host:$('set-host').value,api_url_override:$('set-api').value,github_mirror:$('set-mirror').value,hide_server_settings:$('set-hide').checked,allow_register:$('set-allowreg').checked,allow_remote_config:$('set-allowrc').checked,must_login:$('set-mustlogin').checked,mfa_required:$('set-mfareq').checked,lock_strategy:$('set-lock-strategy').value,lock_ip_enabled:$('set-lock-ip-en').checked,lock_account_enabled:$('set-lock-acct-en').checked,lock_ip_max:numOrUndef('set-lock-ip-max'),lock_account_max:numOrUndef('set-lock-acct-max'),lock_window_secs:numOrUndef('set-lock-window'),lock_ip_secs:numOrUndef('set-lock-ip-secs'),lock_account_secs:numOrUndef('set-lock-acct-secs'),op_log_retention_days:numOrUndef('set-oplog-ret')})});
    if(j.ok){$('set-ok').textContent=t('set.saved');clearSettingsDirty();}else{$('set-err').textContent=j.error||t('app.failed');}
  }catch(e){ if(e.message!=='unauth')$('set-err').textContent=t('app.network_err'); }
  btn.disabled=false; if(btnTop)btnTop.disabled=false;
}
$('set-save').onclick=saveSettings;
$('set-save-top').onclick=saveSettings;
function clearSettingsDirty(){const bar=$('set-savebar');if(bar)bar.classList.remove('dirty');}
function markSettingsDirty(){const bar=$('set-savebar');if(bar)bar.classList.add('dirty');$('set-ok').textContent='';}
document.querySelectorAll('#s-settings .card:first-child input, #s-settings .card:first-child select').forEach(el=>{el.addEventListener('change',markSettingsDirty);el.addEventListener('input',markSettingsDirty);});
let tplTimer=null, tplLastBytes=0, tplLastTime=0, tplSpeed=0;
function fmtMB(n){return (n/1048576).toFixed(2)+' MB';}
function fmtSpeed(bps){return bps>=1048576?(bps/1048576).toFixed(2)+' MB/s':(bps/1024).toFixed(0)+' KB/s';}
async function pollTpl(){
  let j; try{ j=await api('/api/admin/template/status'); }catch(e){ return; }
  if(!j.ok)return;
  const now=Date.now();
  if(tplLastTime>0 && now>tplLastTime && j.downloaded>=tplLastBytes){
    const inst=(j.downloaded-tplLastBytes)/((now-tplLastTime)/1000);
    tplSpeed=tplSpeed>0?tplSpeed*0.6+inst*0.4:inst;
  }
  tplLastBytes=j.downloaded; tplLastTime=now;
  if(j.state==='downloading'||j.running){
    $('tpl-prog').style.display='block'; $('tpl-btn').disabled=true;
    const pct=j.total>0?Math.min(100,j.downloaded/j.total*100):0;
    $('tpl-bar').style.width=pct+'%';
    $('tpl-status').textContent=t('set.tpl_downloading')+(j.version?(' '+j.version):'');
    $('tpl-detail').textContent=(j.total>0?(fmtMB(j.downloaded)+' / '+fmtMB(j.total)+t('app.po')+pct.toFixed(1)+'%'+t('app.pc')):fmtMB(j.downloaded))+
      t('set.tpl_speed')+fmtSpeed(tplSpeed)+(j.source?(t('set.tpl_source')+j.source):'');
    tplTimer=setTimeout(pollTpl,1000);
  }else{
    $('tpl-btn').disabled=false;
    if(j.state==='done'){
      $('tpl-bar').style.width='100%';
      $('tpl-detail').textContent=t('set.tpl_done');
      $('tpl-status').textContent=t('set.tpl_ready')+(j.template_version||j.version||'');
    }else if(j.state==='up-to-date'){
      $('tpl-prog').style.display='none';
      $('tpl-detail').textContent='';
      $('tpl-status').textContent=t('set.tpl_uptodate').replace('{v}',j.version||j.template_version||'');
    }else if(j.state==='error'){
      $('tpl-status').textContent=t('set.tpl_failed')+(j.error||t('app.unknown_err'));
      $('tpl-detail').textContent='';
    }else if(j.template_ready){
      $('tpl-status').textContent=t('set.tpl_ready')+(j.template_version||'');
    }
    if(tplTimer){clearTimeout(tplTimer);tplTimer=null;}
  }
}
$('tpl-btn').onclick=async()=>{
  tplLastBytes=0; tplLastTime=0; tplSpeed=0;
  const j=await api('/api/admin/template/download',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({version:$('tpl-ver').value})});
  if(!j.ok){$('tpl-status').textContent=t('set.tpl_start_failed')+(j.error||'');return;}
  $('tpl-prog').style.display='block'; $('tpl-status').textContent=t('set.tpl_downloading2');
  pollTpl();
};
let UPD={current:'',latest:null};
async function loadUpdate(){
  let j; try{ j=await api('/api/admin/update/status'); }catch(e){ if(e.message!=='unauth')$('upd-current').textContent=t('set.upd_load_fail'); return; }
  if(!j.ok){ $('upd-current').textContent=t('set.upd_load_fail2')+(j.error||t('app.unknown_err')); return; }
  UPD.current=j.current||'';
  $('upd-current').textContent=t('set.upd_current')+j.current+t('set.upd_base')+j.upstream_base+t('set.upd_platform')+j.platform+(j.staged?(t('set.upd_staged')+j.staged_version+t('set.upd_staged2')):'');
  if(j.staged){ showStaged(j.staged_version); }
  if(j.running){ pollUpd(); }
}
$('upd-prerelease').checked=localStorage.getItem('upd-include-prerelease')==='1';
$('upd-prerelease').onchange=()=>{localStorage.setItem('upd-include-prerelease',$('upd-prerelease').checked?'1':'0');};
$('upd-check').onclick=async()=>{
  const btn=$('upd-check'); if(btn.disabled)return; btn.disabled=true;
  $('upd-err').textContent=''; $('upd-result').style.display='none'; $('upd-result').innerHTML='';
  try{
    const j=await api('/api/admin/update/check',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({include_prerelease:$('upd-prerelease').checked})});
    if(!j.ok){ $('upd-err').textContent=j.error||t('set.upd_check_fail'); return; }
    $('upd-result').style.display='block';
    if(!j.has_update){
      $('upd-result').innerHTML='<p class="ok">'+t('set.upd_latest')+esc(j.latest)+t('set.upd_latest2')+'</p>';
      return;
    }
    UPD.latest=j.latest;
    let notesHtml='';
    if(j.notes_unavailable){ notesHtml='<p class="muted">'+t('set.upd_notes_na')+'</p>'; }
    else if(!j.release_notes){ notesHtml='<p class="muted">'+t('set.upd_no_notes')+'</p>'; }
    else { notesHtml='<div class="changelog" id="upd-notes"></div>'; }
    $('upd-result').innerHTML='<p>'+t('set.upd_found')+'<b>'+esc(j.latest)+'</b>'+(j.published_at?(t('set.upd_released')+esc(j.published_at.slice(0,10))+t('app.pc')):'')+'</p>'+notesHtml+'<p><button id="upd-dl">'+t('set.upd_to')+esc(j.latest)+'</button></p>';
    const notesEl=$('upd-notes'); if(notesEl) notesEl.textContent=j.release_notes;
    $('upd-dl').onclick=async()=>{
      if(!(await openConfirm(t('set.upd_confirm').replace('{v}',UPD.latest),t('set.upd_to')+UPD.latest,false)))return;
      startUpdDownload(UPD.latest);
    };
  }catch(e){ if(e.message!=='unauth')$('upd-err').textContent=t('set.upd_check_netfail'); }
  finally{ btn.disabled=false; }
};
async function startUpdDownload(version){
  const j=await api('/api/admin/update/download',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({version})});
  if(!j.ok){$('upd-err').textContent=j.error||t('set.upd_start_failed');return;}
  $('upd-prog').style.display='block';
  updLastBytes=0; updLastTime=0; updSpeed=0;
  pollUpd();
}
let updTimer=null, updLastBytes=0, updLastTime=0, updSpeed=0;
async function pollUpd(){
  let j; try{ j=await api('/api/admin/update/status'); }catch(e){ return; }
  if(!j.ok)return;
  const now=Date.now();
  if(updLastTime>0 && now>updLastTime && j.downloaded>=updLastBytes){
    const inst=(j.downloaded-updLastBytes)/((now-updLastTime)/1000);
    updSpeed=updSpeed>0?updSpeed*0.6+inst*0.4:inst;
  }
  updLastBytes=j.downloaded; updLastTime=now;
  if(j.state==='downloading'||j.state==='extracting'||j.running){
    $('upd-prog').style.display='block';
    const pct=j.total>0?Math.min(100,j.downloaded/j.total*100):0;
    $('upd-bar').style.width=pct+'%';
    $('upd-detail').textContent=j.state==='extracting'?t('set.upd_extracting'):(j.total>0?(fmtMB(j.downloaded)+' / '+fmtMB(j.total)+t('app.po')+pct.toFixed(1)+'%'+t('app.pc')):fmtMB(j.downloaded))+t('set.tpl_speed')+fmtSpeed(updSpeed)+(j.source?(t('set.tpl_source')+j.source):'');
    updTimer=setTimeout(pollUpd,1000);
  }else{
    if(updTimer){clearTimeout(updTimer);updTimer=null;}
    if(j.state==='done'){
      $('upd-bar').style.width='100%';
      $('upd-detail').textContent=t('set.tpl_done');
      showStaged(j.version);
      loadUpdate();
    }else if(j.state==='error'){
      $('upd-err').textContent=t('set.upd_failed')+(j.error||t('app.unknown_err'));
      $('upd-detail').textContent='';
    }
  }
}
function showStaged(version){
  $('upd-result').style.display='block';
  $('upd-result').innerHTML='<p class="ok">'+t('set.upd_staged_msg').replace('{v}',esc(version))+'</p><p><button id="upd-restart">'+t('set.upd_restart')+'</button></p><p class="muted">'+t('set.upd_restart_note')+'</p>';
  $('upd-restart').onclick=async()=>{
    if(!(await openConfirm(t('set.upd_restart_confirm').replace('{v}',version),t('set.upd_restart'),false)))return;
    const j=await api('/api/admin/update/restart',{method:'POST'});
    if(!j.ok){$('upd-err').textContent=j.error||t('set.upd_restart_failed');return;}
    sessionStorage.setItem('upd-just-restarted','1');
    $('upd-result').innerHTML='<p class="muted">'+t('set.upd_restarting')+'</p>';
    setTimeout(()=>waitForServer(0,UPD.current),4000);
  };
}
async function waitForServer(n,oldVer){
  if(n>45){ $('upd-result').innerHTML='<p class="err">'+t('set.upd_timeout')+'</p>'; return; }
  try{
    const r=await fetch('/api/admin/update/status');
    if(r.ok){ const j=await r.json(); if(j.ok&&j.current&&j.current!==oldVer){ location.reload(); return; } }
  }catch(e){}
  setTimeout(()=>waitForServer(n+1,oldVer),2000);
}
if(sessionStorage.getItem('upd-just-restarted')){
  sessionStorage.removeItem('upd-just-restarted');
  document.querySelector('nav button[data-s="settings"]').click();
}
init();
</script>
"#;
