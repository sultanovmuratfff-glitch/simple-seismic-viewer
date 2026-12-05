# Architecture: how big data stays fast

```mermaid
flowchart LR
    S["Disk / SSH / S3 / GCS"] --> C["Two-tier LRU Cache"] --> R["Slice Renderer"]
```

*Full architecture guide coming in Stage B.*
