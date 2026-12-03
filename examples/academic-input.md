# Empirical Evaluation of Latency-Aware Caching

John's research shows that it's been difficult to reduce tail latency without increasing memory overhead (Smith et al., 2024) [1, 2]. In order to test this hypothesis, the researchers conducted the experiment across 4 clusters on 2026-02-14.

It's clear the baseline model can't handle burst traffic above 12,000 requests/second ($p < 0.05$, n = 150). Utilization of the aforementioned methodology reduced p99 latency by 38.4%. The approach remains difficult to deploy on constrained edge nodes.

As noted in the original study, "We don't alter direct quotations during editing."
