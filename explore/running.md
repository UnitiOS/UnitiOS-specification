# Running — Where Uniti Runs, Its Environments, and the Way to Release

*An exploration, not decisions ([rules](README.md#rules)). Discussed with Fareza on 6 Dec 2026.*

**Status: partly landed** (6 Dec 2026): Community OS an organisation running on v1 ([§1](../spec/1-scope.md#purpose), [§2](../spec/2-architecture.md#kernels-modules-and-projections), D-247) and only the web shell served by the core in v1 ([§1 The shell](../spec/1-scope.md#the-shell), D-246) are in the specification; the rest is kept here for §5 and §6 (steps 6 and 7) — see [Made ready to land](#made-ready-to-land). The plan below agreed by Fareza (6 Dec 2026). Prices and offers were checked on 6 Dec 2026 from the sources listed at the end, several of them secondary: **every number is to be checked again before money is spent.**

## The question

Fareza (6 Dec 2026), before implementation starts:

- **Two contradictions.** Where Uniti should ideally run, for speed and for the scale of large organisations; and where it **can** run now, with no money: no cloud, not even a domain.
- **The form:** a web application, a native application, or something else.
- **The milestone.** Implementation in stages, **live from the start** so its progress can be seen — the shell included, at first showing only the birth modules and the core modules, such as the Studio. When the core of v1 is done, the first trial: **building Community OS through the Studio on the live core.** Community OS is like a super module, the place where the community's modules are born, registered with **Uniti as its organisation**. It must be live and run its kernel: people of the community join, log in, are onboarded, and can contribute — build modules, with MCP connected to their own agents. **Fewer than 100 people** at this stage.
- **Infrastructure for now:** a provider such as Vercel, or free credits such as Google Cloud's, with a cheap domain for the time being; the live Community OS moved to other infrastructure later.
- **CI/CD** during implementation, so each change can be seen at once. Fareza asked for it to be explained first, having little experience of it.

## What exists today

| Decided | Where |
|---|---|
| v1 runs **both in the cloud and on an organisation's own servers**, on an ordinary Linux server; the cloud treated as rented servers; no service of one cloud only | [§5](../spec/5-technology.md#specification) (D-120) |
| **The stack:** one Rust program, a journal file of our own, SQLite and DuckDB embedded, **one folder per organisation** | [§5](../spec/5-technology.md#specification) (D-151) |
| Reference machines: a small server (4 cores, 16 GB) for a medium organisation; **one large server** (32 cores, 256 GB) plus one copy for a large insurer | [§6](../spec/6-targets-and-conformance.md#targets-and-failure-criteria) |
| **Reliability:** the copy to the standby machine synchronous, switching by a person | [C1 physical form](../spec/3-components/c1-kernel/05-physical-form.md#replication-and-the-standby-machine) (D-154) |
| **Export and relocation that can be verified**, by the chain of the journal and the fingerprint of the state | [C1 physical form](../spec/3-components/c1-kernel/05-physical-form.md) (D-58, D-153) |
| A passkey is bound to a domain; **a relocation to another domain makes an invitation to register again for every person** | [C7](../spec/3-components/c7-identity.md) (D-174, D-178) |
| **Joining an organisation only by an invitation** from an administrator | [C7](../spec/3-components/c7-identity.md) (D-176) |
| An MCP server reached over the internet uses OAuth: the person logs in on the server's own page and allows the agent | [C7](../spec/3-components/c7-identity.md) |
| **Community OS is itself an organisation, with its own kernel**, and **the home of community modules**, where they are frozen and signed | [§2](../spec/2-architecture.md) (D-38, D-39); [C10](../spec/3-components/c10-module-lifecycle.md) (D-62, D-218) |
| Releases of the system **signed**; how, chosen in §5 | [§5](../spec/5-technology.md) (D-222, D-234) |
| **Who builds v1:** coding agents, with Fareza supervising **through tests and results, not by reading code** | [§6 notes](../implementation/2-stages.md#matters-decided-at-implementation) |

## The analysis

### Three questions, not one

| Question | What it decides | Needs computing power? |
|---|---|---|
| **Where the core runs** — kernel, evaluator, gates | Speed and scale | **Yes — all the heavy work is here** |
| **The form of the shell** — web, desktop, mobile | How it feels, how it is distributed, access to the device | **Hardly.** The shell only shows; the core computes |
| **Who runs it** — Uniti, the organisation, the person | **Cost**, and who bears it | — |

So "web or native" is not a question of computing speed.

### The first contradiction is answered by the design

The same program runs on a laptop, a small server, or a large one; one kernel per organisation lets organisations be spread over machines; a kernel moves between machines by a verified relocation. **For scale, no software has to change; what is missing is only money for machines.**

### Three ways of running, one program

| Way | For whom | The machine | Cost to Uniti |
|---|---|---|---|
| **Local** | Trying it, working offline | One's own laptop | None |
| **Run by oneself** | Organisations, groups | Their own servers | None |
| **Hosted by Uniti** | Many small organisations; **Community OS** | Uniti's servers | Paid |

For the milestone, a **shared, public** instance is unavoidable, so hosting comes first; the local way is not needed for it and is left for later. Its limits when it comes: no standby machine, so for trying and contributing, not for an organisation's real data; laptops on Windows and macOS widen "an ordinary Linux server" — to be checked, not assumed.

### The shell: one web shell, delivered three ways

| Delivery | When |
|---|---|
| **Served by the core, in a browser** | Hosted, or run by oneself — no server of its own |
| A desktop application with the core inside | The local way, later — for example Tauri (Rust, MIT or Apache 2.0); an example, not examined |
| A web application installed on a phone | Later; a native mobile application only if a device needs it (camera, scanner, no signal) |

A native interface per platform is not advised: much more work, for little gain, since computing is not on the client.

### Why Vercel and the like serve only static pages

Vercel's functions have a **read-only file system**, with only a temporary `/tmp` of 500 MB per instance, and persistent data must live in a separate service; the longest run is 5 minutes on the free plan (sources at the end). The core needs the opposite:

| The core needs | Serverless gives |
|---|---|
| **A persistent disk** — the journal and the files of one folder per organisation | A read-only file system; `/tmp` gone with its instance |
| **One writer** of the journal | Many instances at once |
| **A long-lived process** — the evaluator holds the model in memory | Functions that end after a request |
| **Long connections**, for MCP and agents | A limit of duration |

Forcing it would mean storage in an outside PostgreSQL — the written fallback stack, not the chosen one — so **the preview would test another system than production**. The same holds for Google Cloud's serverless services (Cloud Run).

**What fits there:** Uniti's front page, the documentation, static demonstration pages — on Vercel, GitHub Pages, or Cloudflare Pages, free. *To check:* Vercel's free plan is meant for non-commercial use.

**The MCP server is not a separate server:** the API and MCP are served by the core program itself (D-195). One machine holds the core, MCP, and the shell.

### Where the core runs during preview

*Checked 6 Dec 2026; to be checked again.*

| Option | Cost | Note |
|---|---|---|
| **Google Cloud, a plain VM (Compute Engine), with the trial credit** — *chosen by Fareza* | $300 credit, **lost 90 days after signing up**; one per customer; a card needed | **The amount suffices; the time does not.** Claude's estimate, to check with Google's calculator: a VM of 2 vCPU and 4 – 8 GB, with disk and address, about $25 – 50 a month — about $75 – 150 in 90 days |
| Google Cloud, Always Free | One e2-micro VM, in three US regions only, with no end | Small memory; **not known to be enough** for the core, with the evaluator in memory, even for the preview |
| Google for Startups | Larger credits | **Terms for 2026 not verified.** Worth applying for in parallel |
| A small VPS (for example Hetzner) | About €5.5 a month, 40 GB disk | The simple paid fallback after the credit ends |
| Oracle Always Free | $0 | Its allowance cut in 2026 (to 2 cores, 12 GB), use above it stopped automatically: too fragile to rely on |
| Fly.io, Railway | About $1 – 5 | Small free volumes (Railway 0.5 GB); ties to the platform's ways |

**How the credit is used:**

1. Only **a plain VM** — the cloud as a rented server; no Cloud Run, Cloud SQL, Firestore, or other service of one cloud only (D-120).
2. **A budget alert from the first day**, and **no upgrade to a paid account** unless decided — no surprise bill.
3. **A recipe of installation** from the start, so leaving after 90 days takes hours.
4. Startup credits applied for in parallel.

### Domains

- **A cheap temporary domain** for the preview, then **a lasting domain** at production: two domains in all.
- **The domain is not changed during phase 2**, while the kernel of Uniti is built: every change of domain makes every person register a passkey again — handled by the design, but a burden.

## The plan

*Agreed by Fareza (6 Dec 2026).* **Two environments:**

| Environment | When | Nature | Why |
|---|---|---|---|
| **Preview** | During the staged implementation | Live, its progress visible — **may be reset** | The kernel only adds and keeps for ever; while the format of the data may still change, data from then would be carried for ever |
| **Production** | From the end of the core of v1 | The kernel of Community OS — **never reset** | The community's truth: modules, signatures, membership |

**The key:** the kernel of Uniti built in the preview from the end of the core of v1 **is** the production kernel later. It is **moved by a verified relocation**, not built again.

**Joining by invitation** in this phase — the mechanism that exists. Open sign-up comes later (see [Made ready to land](#made-ready-to-land)).

### Phase 0 — Preparing, before the first line of code

| # | Step | Done when |
|---|---|---|
| 0.1 | A temporary domain; `preview.<domain>` for the preview | The domain is active and its DNS can be set |
| 0.2 | A code repository and CI (see [CI/CD](#cicd)) | Builds run on every change |
| 0.3 | A Google Cloud account on the trial credit, a budget alert, one plain Linux VM | The server can be reached; the alert is set |
| 0.4 | **The recipe of installation:** the core as a service, a reverse proxy with automatic HTTPS (for example Caddy, Apache 2.0), a backup of the organisation's folder off the machine | A new server is installed from nothing by following the recipe |
| 0.5 | A front page and documentation on free static hosting | The domain shows Uniti's page |

### Phase 1 — The preview live from the first stage of implementation

| # | Step | Done when |
|---|---|---|
| 1.1 | Every signed release **installed on the preview by itself** (CD) | A change is visible within minutes |
| 1.2 | The shell shows the birth modules and the core modules — the Studio and others | It can be demonstrated |
| 1.3 | **The rule of reset:** while the format may still change, the preview kernel may be wiped; each reset announced | No important data tied to an old format |
| 1.4 | **A separate demonstration kernel** with a sample organisation, reset regularly | Demonstrations never disturb real work |
| 1.5 | Agents connect to the preview by MCP, with the login and allowing already designed | An agent on a web platform reads and writes |
| 1.6 | By invitation only; Fareza the founder and administrator | — |

### Phase 2 — Building Community OS in the preview, after the core of v1

| # | Step | Done when |
|---|---|---|
| 2.1 | **The format of the data frozen.** From here, no reset of the kernel of Uniti | The format of v1 declared stable |
| 2.2 | The kernel of the organisation **Uniti** born — the one moved to production later | It exists, Fareza its founder |
| 2.3 | Community OS built **as a set of modules** — logic and views — through the Studio | Its core modules frozen and installed |
| 2.4 | A few early contributors invited: logging in, onboarding, building a module through their agents | One community module born from a contributor other than Fareza |
| 2.5 | Every lack found **goes back to the specification** through change control, not patched in code | The findings listed |

### Phase 3 — Moving to production

| # | Step | Done when |
|---|---|---|
| 3.1 | **Two machines** — main and synchronous standby — and a backup outside both | A test of turning the main machine off passes |
| 3.2 | **The kernel of Uniti relocated** from the preview, its chain and fingerprint verified | The fingerprint of the state is the same |
| 3.3 | The lasting domain; every person invited to register a passkey again, by the relocation itself | Every contributor can log in again |
| 3.4 | Opened to the community, fewer than 100, by invitation | **The milestone reached** |
| 3.5 | The preview stays, to try new releases before production | — |

### Costs

*Estimates; to be checked.*

| Phase | What | About |
|---|---|---|
| 0 – 2 | A domain, one VM (on the credit for 90 days; then about €6 a month on a small VPS), free static hosting | Little more than the domain while the credit lasts |
| 3 | Two VMs, a backup off the machines, the preview | About €15 – 35 a month |

## CI/CD

### In plain words

| Term | Meaning | Like |
|---|---|---|
| **CI** — continuous integration | Every change of code is **built and tested by itself** | A factory belt where every item is checked by a machine; a faulty one is refused before the store |
| **CD** — continuous delivery | Every change that passes is **delivered to the server by itself** | Items that pass go to the shop at once |
| **Pipeline** | The steps from code to server | The belt |

**Why it matters here:** coding agents write v1, and Fareza supervises through tests and results. **CI is Fareza's main tool for supervising the agents**: a ✓ or ✗ on every change, the conformance cases of the standard, the check of licences.

### The pipeline

*Agreed by Fareza (6 Dec 2026).*

```
 An agent makes a change
          │
 ① CI — automatic checks ─────── failed? → refused; the agent fixes it
          │ all ✓
 ② Fareza approves the merge (from the results, not the code)
          │
 ③ Release — built for Linux, SIGNED, numbered
          │
 ④ CD to the preview — the server fetches the release, checks the signature,
          │              installs, checks health → failed? back to the old version
 ⑤ Smoke test — a few real calls to the API and MCP; the result sent to Fareza
          │
 ⑥ (later) Production — the same release, promoted BY HAND by a person
```

**The checks of step ①, growing with the stages:** format and tidiness of the code; it builds; unit tests; **the standard's conformance cases**; the examples of the system's forms (D-132); **a check of the licences and known weaknesses of libraries** — the licence filter of D-120 applied by a machine.

**Step ④ by pull, not push:**

| Way | How | Judged |
|---|---|---|
| Push | The CI service logs in to the server with a key and installs | The most common; but the CI service holds a key to the server — if it is broken into, so is the server |
| **Pull — chosen** | The server checks every minute for a new release, **verifies its signature**, and installs | The CI service holds no key to the server; it uses the signing of releases already decided; as simple |

### Setting it up, in order

| # | Step | Done when |
|---|---|---|
| 1 | A repository with **a rule of merging**: nothing enters the main branch without ✓ and Fareza's approval | A change that fails its tests cannot be merged |
| 2 | Minimal CI — build and test — **on the first day of implementation**, even over a skeleton | ✓ or ✗ on every change |
| 3 | Signed releases made automatically — *D-305:* builds for the preview, signed by CI's key; releases for production signed by Fareza | Every merge gives a numbered, signed build |
| 4 | The VM from the recipe, with the updater (pull) and an address for checking health | The server installs new releases itself |
| 5 | **A failure on purpose:** a broken release sent | The server goes back to the old version by itself |
| 6 | The smoke test and a notice to Fareza | Every installation reports its result |
| 7 | Checks added per stage; later the gate by hand to production | — |

**What Fareza does himself:** the accounts — repository, Google Cloud, domain; keeping the signing key safe; pressing approve. **The pipeline's files are written by agents.**

**The cost of CI:** on GitHub, CI for **public repositories is free, with no limit of minutes**; private repositories get a small monthly allowance — since October 2026, by secondary sources, a pool in dollars. Rust builds are heavy and use it fast. So **whether v1 is open source has a real cost**. *Decided 9 Dec 2026 (D-299):* open source under Apache-2.0, the repository public.

## Tensions

1. **Freezing the format too early** carries mistakes for ever; **too late** means building Community OS again. The point of freezing is an important decision of the stages.
2. **The operator is Fareza** in the first phases, standby for a failed machine included. The design separates the operator from the organisation's administrator — the operator has no login in an organisation; one person holds both roles at first: allowed, but known.
3. **The credit ends after 90 days**, likely before implementation does.
4. **Not every part of Community OS can be a module.** Its vision includes code hosting — for contributions to v1's own Rust code — which is software, not a module, and stays on an outside Git service. Discussion and knowledge touch [documents](documents.md) (work in progress).
5. **One scenario kernel per contributor**, for trying modules, uses resources — to be counted.

## Made ready to land

*Step 1 of the [order of work](../README.md); agreed by Fareza, 6 Dec 2026.*

1. **Community OS is not part of v1.** It is content — modules, views, onboarding, the community's rules — built through the Studio as **the first modules made after v1 is mature**, like any organisation's modules. "Super module" means **a set of modules** installed in the kernel of the organisation Uniti; no new mechanism. **What v1 must give** is the mechanism Community OS runs on, as for any organisation:

   | Mechanism | In the design today |
   |---|---|
   | Joining by invitation, logging in, agents by MCP | Exists |
   | Drafting, freezing, and signing modules at their home | Exists, the same wherever it runs |
   | **Another organisation fetching a module package from its home** — the kernel of Uniti | **A gap.** Installing a package from any source exists; a door for another organisation to *fetch* a package from a home is not designed. Taken up in step 5 |
   | A scenario kernel per contributor | The mechanism exists; its cost to be counted |
   | The community's discussion and knowledge | Waits for [documents](documents.md) |

   *Landed as D-247; the earlier texts fixed.* **Earlier texts to fix at landing (step 4):** [§1](../spec/1-scope.md#users) says Community OS is not a user of v1's doors; under this plan it is an organisation running on v1, using its doors. Its map of v1's own code, derived from the source repository, stays apart.
2. *Landed in D-246.* **v1 delivers only the web shell served by the core.** The local way, a desktop application, and a phone application come later: not needed for the milestone. So "an ordinary Linux server" stays true for v1; Windows and macOS are not widened now.
3. **In the milestone, invitations are handed over by the administrator** — Fareza — for example as a link in a chat: enough for fewer than 100, with no cost and no outside service. Sending them by e-mail — an outside sender and the domain set up against spam — comes later.
4. **The rest placed where it is decided:**

   | Item | Decided in |
   |---|---|
   | ~~The point of freezing the format of the data~~ — *decided, D-317* | [§6](../implementation/2-stages.md#the-frame-of-implementation) |
   | ~~Whether v1 is open source, now with a cost of CI~~ — *decided, D-299:* Apache-2.0 | [§5](../spec/5-technology.md#specification) |
   | ~~The tools of CI; how releases are signed~~ — *landed, D-303 – D-306* | [§5](../spec/5-technology.md#specification) |
   | ~~Where backups go off the machine; how notices reach the operator~~ — *decided, D-330, D-331* | [§6](../implementation/4-operations.md#unitis-own-installations) |
   | Open sign-up with onboarding | Later, after the milestone |
   | What is not verified — Google for Startups in 2026, an e2-micro, Vercel's terms | Checked before buying, in phase 0 |

## Links to other topics

- **[Interface](interface.md):** the shell must be live from phase 1, so the interface must be mature enough **before the stages of implementation are set**.
- **[Documents](documents.md):** Community OS's discussion is facts, its guide text of meaning (D-248).
- **All three topics are now on the critical path before the stages of implementation** are set in [§6](../spec/6-targets-and-conformance.md).

## Landing map

| Where | What lands |
|---|---|
| [§1 scope](../spec/1-scope.md) and [§2 architecture](../spec/2-architecture.md) — step 4 | **Landed** (D-246, D-247) |
| The module lifecycle — step 5 | The door for fetching a module package from its home |
| [§5 technology](../spec/5-technology.md) — step 6 | Where v1 runs: a plain VM, the cloud as a rented server; free static hosting for the front page and documentation only; the tools of CI; how releases are signed; whether v1 is open source — ***landed*** *(D-299, D-303 – D-306)* |
| [§6 implementation](../spec/6-targets-and-conformance.md) — step 7 | ***Landed:*** *the two environments, the four phases as the frame, the point of freezing the format (D-317, D-318); backups off the machine and notices to the operator (D-330, D-331).* Still to land: the pipeline, installing by pull, as the way Fareza supervises; invitations handed over by hand in the milestone |
| Later | Open sign-up; e-mail for invitations; the local way, desktop, phone |

## Next step

Lands with steps 4 – 7 of the [order of work](../README.md). Before then, nothing is bought.

## Sources

Checked 6 Dec 2026.

- [Vercel — Limits](https://vercel.com/docs/limits); [Runtimes](https://vercel.com/docs/functions/runtimes); [Maximum duration](https://vercel.com/docs/functions/configuring-functions/duration)
- [Google Cloud — Free features and trial offer](https://docs.cloud.google.com/free/docs/free-cloud-features); [Free Program](https://cloud.google.com/free); [the $300 credit and its 90 days (Oct 2026)](https://blog.6yuwei.com/en/2026/10/19/google-cloud-300-free-trial-guide/); [Free tier 2026](https://fastero.com/blog/google-cloud-free-tier); [credits 2026](https://klymentiev.com/blog/free-google-cloud-credits)
- [Free tiers side by side (Dec 2026)](https://flaviocopes.com/hosting-free-tiers/); [Hetzner after its April 2026 increase](https://agentdeals.dev/hetzner-alternatives); [Free backend hosting 2026](https://gregale.dev/articles/free-backend-hosting-tiers-compared); [Fly.io 2026](https://expresstech.io/7-fly-io-alternatives-in-2026-real-pricing-after-the-free-tier-died/)
- [GitHub — Billing for Actions](https://docs.github.com/en/billing/managing-billing-for-github-actions/about-billing-for-github-actions); [How Actions is measured](https://docs.github.com/en/billing/concepts/product-billing/github-actions); [Actions pricing changes in 2026](https://dev.to/kalemi/github-actions-pricing-changes-in-2026-4g0j)
