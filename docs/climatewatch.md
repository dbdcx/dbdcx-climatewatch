# climatewatch

A [dbdcx](https://github.com/dbdcx/dbdc-extension-sdk) extension. The historical greenhouse gas emissions of countries and the content of their climate pledges, from Climate Watch of the World Resources Institute.

It is a port of the functions for this source in the DuckDB extension [opendata](https://github.com/am2222/duckdb-opendata),
and keeps their names, arguments and columns.

| Function | |
| --- | --- |
| [`climatewatch_historical_emissions`](#climatewatch_historical_emissions) | Historical greenhouse gas emissions by country, sector and gas |
| [`climatewatch_ndc_content`](#climatewatch_ndc_content) | National climate pledges (NDCs): content by indicator |

An argument that is left out or NULL has its default.

A value that does not have the type of its column is NULL.

## Access

The host has to grant the functions the origin `https://www.climatewatchdata.org`. In a browser the source also has to allow requests from other origins (CORS).

## Functions

### climatewatch_historical_emissions

`climatewatch_historical_emissions(country => …)`: Historical greenhouse gas emissions by country, sector and gas.

```sql
SELECT * FROM climatewatch_historical_emissions(country => 'USA') LIMIT 10
```

| Argument | Type | Default | |
| --- | --- | --- | --- |
| `country` | varchar |  | ISO 3166 alpha-3 country code, e.g. USA; every country when left out (about 24 requests) |

| Column | Type | |
| --- | --- | --- |
| `id` | bigint | Record id. |
| `iso_code3` | varchar | ISO 3166 alpha-3 country code, or a region's code. |
| `country` | varchar | Country or region. |
| `data_source` | varchar | Dataset the series comes from, e.g. Climate Watch, PIK. Each covers its own sectors, gases and years: compare within one. |
| `sector` | varchar | Sector of the emissions. |
| `gas` | varchar | Gas, or All GHG for all of them. |
| `unit` | varchar | Unit of the values, e.g. MtCO₂e (million tonnes of CO2 equivalent). |
| `emissions` | json | The yearly series: a list of {year, value}. |

### climatewatch_ndc_content

`climatewatch_ndc_content(iso_code3)`: National climate pledges (NDCs): content by indicator.

```sql
SELECT * FROM climatewatch_ndc_content('USA') LIMIT 10
```

| Argument | Type | Default | |
| --- | --- | --- | --- |
| `iso_code3` | varchar | required | ISO 3166 alpha-3 country code, e.g. USA |

| Column | Type | |
| --- | --- | --- |
| `id` | bigint | Record id. |
| `iso_code3` | varchar | ISO 3166 alpha-3 country code. |
| `country` | varchar | Country. |
| `source` | varchar | Who compiled the indicator. |
| `global_category` | varchar | Top-level category of the indicator. |
| `overview_category` | varchar | Category of the indicator within the top level. |
| `sector` | varchar | Sector the value is about; NULL when it is about the whole pledge. |
| `subsector` | varchar | Subsector the value is about. |
| `indicator_id` | varchar | Short name of the indicator. |
| `indicator_name` | varchar | Name of the indicator. |
| `value` | varchar | The pledge's value for the indicator, as text. |

## How it reads

Planning sends no requests: the columns are part of the extension, and wrong arguments fail there.

One worker asks for pages, first for one, then for 2 and 4 at a time, until a page is not full.
Records are parsed one by one.

Requests are sent up to 3 times if they fail or the server answers 500, 502, 503 or 504. Events for the log of the host are
`read`, with the `rows`, and `retry`, with the `url` and the `status`.

## Build and test

`bazel build //:climatewatch` builds `bazel-bin/climatewatch.wasm`. `bazel test //...` runs the tests, rustfmt and clippy:

- `unit_test` tests the parts of the reader.
- `read_test` runs the compiled extension with `dbdcx-driver`, which answers its requests with short excerpts of real answers
  in `tests/`.
- `hyper_test_chromium` installs the extension in Hyper and plans the functions there. It sends no requests.

### How this repository uses the SDK

The SDK is the Bazel module `dbdcx`, pinned to a commit in `MODULE.bazel`. It brings the rule `dbdcx_rust`, the crate
`dbdcx` with its Arrow crates, the test hosts and the lint tests. Bazel reads some things only from the root module, so
this repository repeats them and has to update them with the pin:

- the Rust toolchain (`MODULE.bazel`)
- `.bazelversion`, and the flags of `.bazelrc`, e.g. for the isolated crates of the SDK
- the SDK workflow commit in `.github/workflows/build.yml` and `.github/workflows/release.yml`

To change the SDK and the extension together, point Bazel to a local checkout in `.bazelrc.user`, which git ignores:

```
common --override_module=dbdcx=/absolute/path/to/dbdc-extension-sdk
```

Afterwards push the SDK, update `commit` in `MODULE.bazel` and in both workflows, and test without the override.

## License

The functions are from [duckdb-opendata](https://github.com/am2222/duckdb-opendata), which is under the
[MIT license](../LICENSE-duckdb-opendata). The data:

| Source | License | Attribution |
| --- | --- | --- |
| [climatewatch](https://www.climatewatchdata.org/) | CC BY 4.0 (the sources Climate Watch redistributes have their own terms) | Climate Watch, World Resources Institute |
