<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="logo/banner-dark-theme.svg">
    <img src="logo/banner-light-theme.svg" alt="dbdcx" width="180">
  </picture>
</p>
<p align="center"><strong>Climate Watch</strong></p>

---

A [dbdcx](https://github.com/dbdcx/dbdc-extension-sdk) extension. The historical greenhouse gas emissions of countries
and the content of their climate pledges, from Climate Watch of the World Resources Institute.
[More](docs/climatewatch.md).

```sql
SELECT * FROM climatewatch_historical_emissions(country => 'USA') LIMIT 10
```

```sh
bazel build //:climatewatch   # bazel-bin/climatewatch.wasm
bazel test //...
```

`dbdcx.yaml` declares the extension. A tag `v<version>` publishes a signed release, with the workflow of the SDK.
