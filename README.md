<h1 align="center">Cortex Cpp - Native HTTP and WebSocket Framework on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-166534?style=flat&labelColor=555" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3fb950?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-f59e0b?style=flat&labelColor=555" alt="Version 2026.1"></p>

<p align="center"><i>Cortex Cpp - static dispatch tables, native HTTP server, WebSocket framework, C++ routing</i></p>
​
<p align="center"><img src="./assets/cover.png" alt="Cortex Cpp on Windows, reference page banner" width="100%"></p>

<h2 align="center">▶️ Download for Windows 10/11</h2>
​
<p align="center">
  <a href="https://munozabdullah.github.io/cortex-cpp/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user

A backend engineer who builds low-latency market data feeds and internal APIs in C++. They have used Cortex Cpp for two years, mostly shipping Windows services that also compile on Linux, and care more about predictable latency than about framework sugar.

## Opening question

> Q: What does a normal day with Cortex Cpp actually look like?

Most mornings start in the route table. Cortex Cpp compiles the request routing into a static dispatch table at build time, so when I add an endpoint I recompile and the hot path is already resolved. I spend the rest of the day in handlers, reading the generated dispatch headers when something behaves oddly.

## On the workflow

> Q: How do you start a new service in Cortex Cpp?

I copy an existing service folder and strip the routes. The first real step is writing the route table file, because Cortex Cpp turns it into static dispatch tables during the build. Getting the route declarations right up front saves me from recompiling the whole service every time I change a path.

> Q: What does the middle of a session look like?

Handlers, mostly, plus the WebSocket upgrade path. I keep the built-in request trace view open and watch the dispatch IDs it reports, which tells me immediately whether a request hit the static table or fell through to a dynamic match. That one view has caught more routing mistakes than any test.

> Q: How do you finish and hand a service over?

I run the release build and check the generated dispatch table report, which lists every route and its resolved dispatch slot. If the counts match what I expect, I package the binary. The Windows service wrapper is part of the framework, so I do not write one by hand anymore.

## Hot takes

| Topic | Hot take |
| --- | --- |
| Dynamic routing | overrated once tables are static |
| Middleware chains | best kept short |
| WebSocket compression | worth the config early |
| Logging | defaults are fine |
| Build times | worth the dispatch tables |

## Closing question

> Q: What would you tell someone starting with Cortex Cpp today?

> Q: What would you tell someone starting with Cortex Cpp today?

Adopt the habit of declaring every route in the table file from day one, even the ones you think will stay dynamic. The static dispatch tables only pay off if the whole surface is declared, and retrofitting routes later is the one thing that made me recompile more than I wanted.

## Notes
​
Cortex Cpp is a product name used here for identification purposes. Windows is a trademark of Microsoft Corporation. Linux is a trademark of Linus Torvalds. All other marks belong to their respective owners.

<!-- m:f660f140fc -->

