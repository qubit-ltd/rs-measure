# Qubit Measure

[![Rust CI](https://github.com/qubit-ltd/rs-measure/actions/workflows/ci.yml/badge.svg)](https://github.com/qubit-ltd/rs-measure/actions/workflows/ci.yml)
[![Coverage](https://img.shields.io/endpoint?url=https://qubit-ltd.github.io/rs-measure/coverage-badge.json)](https://qubit-ltd.github.io/rs-measure/coverage/)
[![Crates.io](https://img.shields.io/crates/v/qubit-measure.svg?color=blue)](https://crates.io/crates/qubit-measure)
[![Rust](https://img.shields.io/badge/rust-1.100.1+-blue.svg?logo=rust)](https://www.rust-lang.org)
[![License](https://img.shields.io/badge/license-Apache%202.0-blue.svg)](LICENSE)
[![English Document](https://img.shields.io/badge/Document-English-blue.svg)](README.md)

为 Rust 提供可持久化的类型化 Decimal 量值、显式单位、可选的任意精度有理数量值与近似 `uom` 桥接。

## 1. 安装与快速开始

默认构建只包含精确 Decimal 核心，不编译 `uom`：

```toml
[dependencies]
qubit-measure = "0.9"
rust_decimal = "1.39"
serde_json = "1.0"
```

需要近似 `f64` 桥接时显式启用：

```toml
[dependencies]
qubit-measure = { version = "0.9", features = ["uom"] }
rust_decimal = "1.39"
serde_json = "1.0"
uom = { version = "0.38", default-features = false, features = ["f64", "si", "std"] }
```

```rust
use qubit_measure::{ConversionOptions, MeasurementError, measurement, unit};
use rust_decimal::RoundingStrategy;
use serde_json::json;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 接收用户输入并保留原单位持久化，同时为应用生成米值。
    let original = measurement::Length::parse_strict("50.0 cm")?;
    let meters = original.convert_to_with_options(
        unit::Length::Meter,
        ConversionOptions::fixed_scale(4, RoundingStrategy::MidpointNearestEven)?,
    )?;
    assert_eq!(meters.value.to_string(), "0.5000");

    let stored = serde_json::to_value(original)?;
    assert_eq!(stored, json!({"quantity":"length","value":"50.0","unit":"cm"}));
    let restored: measurement::Length = serde_json::from_value(stored)?;
    assert_eq!(restored, original);
    assert_eq!(restored.value.to_string(), "50.0");
    assert_eq!(restored.value.scale(), 1);

    match measurement::Time::parse_strict("1 year") {
        Err(MeasurementError::NonCanonicalUnit { canonical, .. }) => {
            println!("请使用规范时间单位：{canonical}");
        }
        result => panic!("预期得到非规范单位错误，实际为 {result:?}"),
    }
    println!("{original} = {meters}");
    Ok(())
}
```

保存的数据仍是原始输入 `50.0 cm`，`0.5000 m` 只是派生结果。JSON 为
`{"quantity":"length","value":"50.0","unit":"cm"}`；反序列化后会恢复原值、单位和
scale。严格解析会拒绝非规范时间输入 `1 year`，并提供规范替代值 `a (365 d)`。
示例会输出“请使用规范时间单位：a (365 d)”以及 `50.0 cm = 0.5000 m`。
`Measurement<U>` 保存一个 `Decimal` 和一个类型化单位。`measurement::*` 中的别名与
`unit::*` 中的枚举覆盖 57 个 quantity family。

完整的定标换算与 JSON 持久化示例见 [basic_usage](examples/basic_usage.rs)。运行 `cargo run --example basic_usage`，可检查四位小数和三字段 JSON 记录。

绝对温度使用 [`Temperature`](https://docs.rs/qubit-measure/latest/qubit_measure/measurement/type.Temperature.html)，温度差使用 [`TemperatureInterval`](https://docs.rs/qubit-measure/latest/qubit_measure/measurement/type.TemperatureInterval.html)。因此 `0 °C` 换算为 `273.15 K`，而 `1 °C` 的温度差换算为 `1 K`；两者的 quantity 名分别是 `temperature` 和 `temperature_interval`。

## 2. 三字段 JSON 契约

Serde 使用带 quantity 校验的 wire format：

```json
{
  "quantity": "length",
  "value": "50.0",
  "unit": "cm"
}
```

三个字段都必须存在。`quantity` 是稳定的 `snake_case` 标识，`value` 是 Decimal 字符串，
`unit` 序列化和反序列化时都只接受规范符号；别名会被拒绝。如果 quantity 与目标 Rust
类型不匹配，反序列化也会失败。额外字段会被忽略，允许未来添加元数据。
反序列化时，每个已解码字符串字段最多接受 1,048,576 个 UTF-8 字节。该限制在 Serde
构造字符串之后执行，只约束字段是否被接受以及后续解析工作量；它不限制传输 payload，
也不保证反序列化之前的内存分配上限。此类限制应在传输层或 deserializer 边界配置。

配置字段若明确需要紧凑文本，可显式使用
`#[serde(with = "qubit_measure::measurement_text")]`。该适配器序列化规范字符串（例如
`"2 MiB"`），反序列化时采用严格解析；默认三字段表示保持不变。可选字段使用
`#[serde(default, with = "qubit_measure::measurement_text::option")]`：存在的值仍为规范
字符串，缺失值表示为 `null`。

## 3. Decimal 精度与舍入

`convert_to` 不会把持久化值、系数、偏移或中间结果转换成 `f64`。单位系数使用经过校验的
Decimal 有理数，因此 `5 / 9`、精确 SI 前缀及精确英美制定义不会在声明时被舍入。所有
内建换算系数和偏移统一放在 crate 内部的 `consts.rs`，并按 quantity 分组。精确及派生定义
遵循 [BIPM SI Brochure](https://www.bipm.org/en/publications/si-brochure)、
[NIST 换算资料](https://www.nist.gov/pml/owm/metric-si/unit-conversion)、
[NIST Handbook 44](https://www.nist.gov/pml/owm/nist-handbook-44-current-edition) 和
[2022 CODATA](https://physics.nist.gov/cuu/Constants/)。数值策略按单位记录在机器可读的
[单位定义来源清单](doc/unit-definition-provenance.tsv)中。

使用 pi 或 tau 的单位因子由有限 23 位小数 pi 值 `314159265358979323846264/10^23`
通过精确有理数运算派生（tau 严格等于该输入的两倍）；派生运算不再舍入，但无理数物理定义
仍是近似值。Footlambert（`fl`）、Oersted（`Oe`）和平方度（`°²`）使用独立存储的有限近似，
清单分别记录其表示以及历史舍入信息是否可得。Decimal 运算可以精确保留这些已存有理数，但不能让
近似的物理定义变成精确值。

Btu (IT) 的精确定义为 `1055.05585262 J`，依据
[NIST SP 811 脚注 9](https://www.nist.gov/pml/special-publication-811/nist-guide-si-footnotes)。
本次修正了原先的 `1055.056 J` 系数及其派生的热容、比热容系数。已存储的数值和单位无需
更改格式；缓存的派生值应根据原始数值和单位重新计算。

```rust
use qubit_measure::{
    ConversionOptions, measurement, unit,
};
use rust_decimal::{Decimal, RoundingStrategy};

fn main() -> Result<(), qubit_measure::MeasurementError> {
    let value = measurement::Length::new(Decimal::ONE, unit::Length::Meter);
    let options = ConversionOptions::fixed_scale(
        4,
        RoundingStrategy::MidpointNearestEven,
    )?;
    let feet = value.convert_to_with_options(unit::Length::Foot, options)?;
    assert_eq!(feet.value.to_string(), "3.2808");
    Ok(())
}
```

`ConversionOptions::maximum_precision()` 不指定固定输出 scale。换算过程先进行精确有理数
计算；若结果不能被 Decimal 精确表示，则在 mantissa 可容纳的最高 scale 上按 nearest-even
舍入，并规范化末尾零。`rounding() == None` 只表示没有选择 fixed-scale 策略，不表示表示
边界上绝不会舍入。`fixed_scale(0..=28, strategy)` 则按指定策略舍入并保留恰好指定的小数
位数。结果超出 Decimal 范围时返回 `ValueOutOfRange`；数值可表示但不能保留指定 scale 时
返回 `OutputScaleUnrepresentable`。当源和目标定义相同时，maximum-precision 换算是 no-op，
当源、目标定义在数学上等价时，会保留原始 Decimal 的 scale 和末尾零。

派生的 `PartialEq` 和 `Eq` 比较存储的 Decimal 与单位字段，因此结构上
`1 m != 100 cm`。精确物理相等应使用 `equivalent_to`，跨单位精确排序应使用
`try_cmp_exact`；两者始终使用有理数运算，不应用 Decimal 输出舍入策略。

### 任意精度有理数量值

通过 `qubit-measure = { version = "0.9", features = ["exact"] }` 启用精确类型。

```rust
use qubit_measure::{ExactLimits, ExactMeasurement, unit::Length};

fn main() -> Result<(), qubit_measure::ExactError> {
    let limits = ExactLimits::new(65_536, 65_536, 65_536);
    let original = ExactMeasurement::<Length>::parse_with_limits("1/3 in", limits)?;
    let millimeters = original.convert_to_with_limits(Length::Millimeter, limits)?;
    assert_eq!(millimeters.to_string(), "127/15 mm");
    assert_eq!(millimeters.convert_to(Length::Inch)?, original);
    Ok(())
}
```

用 `ExactValue` 独立解析数值，或直接与 `BigRational` 互换。支持带符号的整数、分数和
普通小数，例如 `+.5` 和 `1.`。`ExactLimits` 限制 UTF-8 输入字节数及约分后的分子、分母
各自占用的二进制位数。解析不可信输入时可使用 `parse_with_limits` 或
`deserialize_with_limits`，后者的原始报文大小可在反序列化器或传输层另设上限。

精确记录的格式为 `{"quantity":"length","value":"127/15","unit":"mm"}`，由
`ExactMeasurement<Length>` 读取，数值和单位都要求使用规范文本。既有 Decimal 记录仍由
`Measurement<Length>` 读取。需要 Decimal 时，使用 `to_decimal_strict` 无损降级，或者通过
`to_decimal_with_options` 显式选择舍入策略。

严格换算只在能约去共同因子时使用含近似系数的定义。例如，`1/7 turn` 可精确换算为
`360/7 °`，而度换算为弧度会返回近似定义错误。可通过 `Unit::definition_precision`
查询单位的精度策略。

## 4. 确定性默认配置

`convert_to` 始终使用不可变的 `ConversionOptions::DEFAULT`：不指定固定 scale，在表示边界
按 nearest-even 舍入；除上述同定义 no-op 外，输出会被规范化。crate 不包含进程级可变
换算状态。需要固定输出 scale 和舍入策略时，应显式调用 `convert_to_with_options`。

## 5. 严格与宽松解析

`Unit::parse_strict` 只接受规范符号；遇到已知别名时返回 `NonCanonicalUnit` 并给出规范替代。
`FromStr`、`Measurement::from_str` 和默认 Serde 反序列化都采用这一严格契约。只有显式调用
`Unit::parse_lenient` 或 `Measurement::parse_lenient` 时才接受已声明别名。规范符号与别名
必须互不相交。

```rust
use qubit_measure::{Unit, unit};

fn main() -> Result<(), qubit_measure::MeasurementError> {
    assert_eq!(unit::Time::parse_lenient("year")?, unit::Time::CommonYear365);
    assert!(unit::Time::parse_strict("year").is_err());
    assert_eq!(unit::Time::parse_strict("a (365 d)")?, unit::Time::CommonYear365);
    assert!("1 year".parse::<qubit_measure::measurement::Time>().is_err());
    assert_eq!(
        qubit_measure::measurement::Time::parse_lenient("1 year")?.unit,
        unit::Time::CommonYear365,
    );
    Ok(())
}
```

`Time::Minute` 也接受宽松别名 `m`，但显示、严格解析和 Serde 始终保留规范符号
`min`。紧凑 measurement 会按已知单位后缀匹配；如果存在多个合法的数值/单位切分，
返回 `AmbiguousMeasurement`，不会静默选择其中一种解释。
以 `.`、`+` 或 `-` 开头的单位符号或别名必须与 Decimal 数值使用空白分隔；
其紧凑形式会作为有歧义的数值边界被拒绝（例如应写成 `1.25 +cu`）。

measurement 数值支持普通和科学计数法 Decimal 文本，并按最终数值判断精确可表示性：
例如 `1.0e-28 m` 可以解析，需要舍入的值则返回
`UnrepresentableMeasurementValue`。解析器会保留 Decimal 能容纳的最大输入 scale；
语法错误返回 `InvalidMeasurementSyntax`。

默认解析和 `FromStr` 拒绝超过 1,048,576 个 UTF-8 字节的 measurement 文本。
可以通过显式选项设置更小或更大的限制：

```rust
use qubit_measure::{MeasurementParseOptions, measurement};

fn main() -> Result<(), qubit_measure::MeasurementError> {
    let options = MeasurementParseOptions::default().with_max_text_bytes(64);
    let length = measurement::Length::parse_strict_with_options("1.00e0 m", &options)?;
    assert_eq!(length.value.scale(), 2);
    Ok(())
}
```

超限输入会在 Decimal 或单位扫描开始前返回 `MeasurementTextLimitExceeded`。

### 精确 `std::time::Duration` 适配

`Measurement<Time>` 通过标准 `From` 和 `TryFrom` 实现与
`std::time::Duration` 双向转换。转换精确到纳秒；负值、亚纳秒值和越界值会直接报错，
不会隐式舍入。

该适配不能替代 `Duration` 专用 codec。`Measurement<Time>` 使用
`{"quantity","value","unit"}` 三字段 measurement 记录，Serde 反序列化只接受规范单位
符号。已有的 `std::time::Duration` 字段可按格式需求选择 `qubit-datatype` 提供的 codec；
该 crate 默认不启用 `duration`，必须显式开启。若配置结构体使用 Serde 派生，请添加以下依赖：

```toml
[dependencies]
qubit-datatype = { version = "0.15", features = ["duration"] }
serde = { version = "1.0", features = ["derive"] }
```

使用 [`qubit_datatype::serde::duration_with_unit`](https://github.com/qubit-ltd/rs-datatype/blob/main/src/serde/duration_with_unit.rs)
序列化为带单位文本，可精确保留亚毫秒精度；若业务有意舍弃亚毫秒精度，可使用
[`qubit_datatype::serde::duration_millis`](https://github.com/qubit-ltd/rs-datatype/blob/main/src/serde/duration_millis.rs)
序列化为 `u64` 毫秒数，该格式按最近值舍入，恰好一半时向上舍入（例如 1500 µs → 2 ms）。
舍入后的毫秒数超过 `u64::MAX` 时会报错。这两个 codec 都不使用
`Measurement<Time>` 的三字段记录。

### 精确信息大小适配

`Information` 支持 bit、byte，十进制 `kB` 到 `TB`，以及二进制 `KiB` 到
`TiB`。定义遵循 IEC 80000-13:2025，并以 byte 作为精确基准单位。
`u64::try_from` 和 `usize::try_from` 只返回精确的整 byte 数；负值、非完整
byte 和越界值会被拒绝，不进行舍入。反向的 `From<u64>` 会无损构造以 byte
为单位的信息量。

## 6. 歧义单位别名

有歧义的概念使用带限定词的枚举名和规范符号。常见输入字符串只在宽松解析中保留。

| Quantity | 显式变体 | 规范符号 | 宽松别名 |
| --- | --- | --- | --- |
| 时间 | `CommonYear365` | `a (365 d)` | `a`, `yr`, `year` |
| 能量 | `ThermochemicalCalorie` | `cal (th)` | `cal` |
| 能量 | `ThermochemicalKilocalorie` | `kcal (th)` | `kcal` |
| 能量 | `BritishThermalUnitInternationalTable` | `Btu (IT)` | `Btu`, `BTU` |
| 功率 | `MechanicalHorsepower` | `hp (mechanical)` | `hp` |
| 体积 | `UsFluidOunce` | `fl oz (US)` | `fl oz` |
| 体积 | `UsCustomaryCup` | `cup (US customary)` | `cup` |
| 体积 | `UsLiquidPint` | `pt (US liq)` | `liq pt` |
| 体积 | `UsLiquidQuart` | `qt (US liq)` | `liq qt` |
| 体积 | `UsLiquidGallon` | `gal (US)` | `gal` |
| 体积流量 | `UsGallonPerMinute` | `gal (US)/min` | `gal/min` |
| 质量密度 | `PoundPerUsGallon` | `lb/gal (US)` | `lb/gal` |

热容和比热容中的 calorie、Btu 变体使用相同的 thermochemical 和 International Table 限定。
`CommonYear365` 精确等于 31,536,000 秒，是固定时长而不是日历模型。

`MillimeterOfMercury` 采用精确的 Torr 等价值 `101325 / 760 Pa`
（`20265 / 152 Pa`）。其规范符号为 `mm Hg`，宽松解析也接受 `mmHg`。该值不同于
部分换算表采用的 conventional `133.3224 Pa` 舍入值。若应用需要该 conventional
值，应定义外部单位，不能假定当前变体采用该值。可选 `uom` 桥接通过 Pascal 基单位
应用这一精确定义，而不采用 `uom` 的 conventional millimeter-of-mercury 系数。参见
[NIST SP 811 Chapter 5](https://www.nist.gov/pml/special-publication-811/nist-guide-si-chapter-5-units-outside-si)
和 [Appendix B.9](https://www.nist.gov/pml/special-publication-811/nist-guide-si-appendix-b-conversion-factors/nist-guide-si-appendix-b9)。

## 7. 外部单位族

`Unit`、`ConversionFactor` 和 `UnitDefinition` 均为公开 API。导出的宏支持编译期扩展，
不引入运行时注册表，也不强制要求 `uom` 映射。
精确的 `define_unit_family!` 宏通过 `qubit-measure` 解析生成的 Decimal 类型；其 Serde
实现要求调用方直接声明 `serde`。最小依赖如下：

```toml
[dependencies]
qubit-measure = "0.9"
serde = "1.0"
```

若业务代码直接使用 `Decimal` 或调用 `impl_uom_unit!`，还须直接声明 `rust_decimal`。
使用 `uom` 类型的代码也须直接声明 `uom`，并启用 `qubit-measure` 对应 feature。

```rust
use qubit_measure::{Unit, define_unit_family};

define_unit_family! {
    pub enum CustomLength for "custom_length" {
        Base => { symbol: "cu"; coefficient: 1; }
        Half => {
            symbol: "hcu";
            coefficient: 1 / 2;
            aliases: ["half-cu"];
        }
    }
}

fn main() -> Result<(), qubit_measure::MeasurementError> {
    assert_eq!(CustomLength::parse_lenient("half-cu")?, CustomLength::Half);
    Ok(())
}
```

宏会生成规范显示、严格和宽松解析、Serde、枚举遍历及精确定义。可选 `uom` 桥接通过
`impl_uom_unit!` 在消费者自己的 feature 配置下单独添加。外部代码也可以手工实现
`Unit`。Measurement Serde 直接使用 `Unit` 的符号和解析契约，因此手工单位无需另外实现
`Serialize` 或 `Deserialize`。

每个单位族都遵守以下元数据契约：

- `quantity` 是非空 ASCII `snake_case`，以小写字母开头，且没有开头、结尾或连续下划线；
- 规范符号非空且互不重复，并且不得包含开头或结尾的 Unicode 空白字符；
- 别名非空且互不重复，并且不得包含开头或结尾的 Unicode 空白字符；
- 别名不得等于单位族中的任何规范符号；
- 宏生成的单位族在编译期接受检查；
- 手工 `Unit` 实现应在测试中调用 `assert_unit_family_valid`；
- stable Rust 无法证明手工枚举的 `all()` 没有遗漏任何变体。

## 8. 近似 `uom` 桥接

该桥接只在显式启用默认关闭的 `uom` Cargo feature 后存在。未启用时，`UomUnit`、
`try_to_uom_approx`、`to_uom_approx` 和 `from_uom_approx` 均不在 API 中。启用后，
映射到 `uom` 的 family 会实现 `UomUnit`。`_approx` 后缀是有意设计：适配器会跨越
`Decimal <-> f64`，因此可能损失精度。出站换算先依据单位定义进行精确有理仿射运算，再将
基准值转成 `f64`。入站换算从已有的 `f64` 基准值开始，使用近似反向计算。之后若通过
`uom` 自带的非基准单位 getter 读取，仍按 `uom` 自身的系数计算；两个库对同名单位定义不同时，
显示数值可能不同。浮点精度损失也意味着经过 `to_uom_approx` 和 `from_uom_approx` 往返不保证
恒等。持久化单位换算 `convert_to` 不使用该桥接。

外部 `UomUnit` 实现必须实现 `try_to_uom_approx`，以便返回 definition 错误；默认提供的
`to_uom_approx` 是便捷包装，只要 fallible 方法返回错误就会 panic。

下游只要直接使用 `uom` 类型，就必须直接声明 `uom` 依赖：

```toml
[dependencies]
qubit-measure = { version = "0.9", features = ["uom"] }
rust_decimal = "1.39"
uom = { version = "0.38", default-features = false, features = ["f64", "si", "std"] }
```

```rust
use qubit_measure::{measurement, unit};
use rust_decimal::Decimal;
use uom::si::length::meter;

fn main() {
    let value = measurement::Length::new(Decimal::new(50, 0), unit::Length::Centimeter);
    assert_eq!(value.to_uom_approx().get::<meter>(), 0.5);
}
```

适合二进制浮点语义的量纲计算仍可使用 `uom`，然后在持久化边界显式适配结果。

## 测试

项目 CI 检查会通过 feature 矩阵运行全部四组独立消费者夹具。根目录的 `cargo test`
不会自动发现这些独立 manifest；以下命令也可用于本地运行。第一条检查外部宏和定义路径；
第二条检查最小公开 Decimal API；第三条检查可选 `uom` 桥接；最后一条在同时构建两个消费者时
检查 feature 统一行为。

```bash
# 使用默认 feature 集运行测试
cargo test

# 使用项目声明的全部 feature 运行测试
cargo test --all-features

# 本地运行独立消费者夹具（项目 CI 矩阵也会运行）
cargo test --manifest-path fixtures/downstream-default/Cargo.toml
cargo check --manifest-path fixtures/downstream-minimum/Cargo.toml
cargo test --manifest-path fixtures/downstream-uom/Cargo.toml
cargo test --manifest-path fixtures/feature-unification/Cargo.toml --workspace

# 运行当前 crate 的项目 CI 检查
./.infra/bin/ci-check.sh

# 检查代码覆盖率
./.infra/bin/coverage.sh
```

## 许可证

Copyright (c) 2025 - 2026. Haixing Hu. All rights reserved.

本项目基于 Apache License 2.0 授权。完整许可证文本请参阅
[LICENSE](LICENSE)。

## 贡献

欢迎贡献。请遵循 Rust API 指南，及时更新公共 API 文档与测试，并在提交
Pull Request 前运行 `./.infra/bin/align-ci.sh`格式化代码，运行`./.infra/bin/ci-check.sh`对齐CI要求。

## 作者

**Haixing Hu** - *Qubit Co. Ltd.*

仓库地址：[https://github.com/qubit-ltd/rs-measure](https://github.com/qubit-ltd/rs-measure)
