# @tagkyon/lintree

```bash
npm install @tagkyon/lintree
```

A protocol for trees stored as flat arrays: you keep your own type, say a few things about
its rows, and get the walks and the queries (such as the least common ancestor) already written.

This is the TypeScript package. It answers what the Rust crate of the same name does:
see the [repository](https://github.com/tagkyon/lintree) for what a linear tree is, and
for the example.

```ts
import { PostOrderLayout, lca, preOrderWalker, type WalkableTree } from "@tagkyon/lintree";
```

Apache-2.0.
