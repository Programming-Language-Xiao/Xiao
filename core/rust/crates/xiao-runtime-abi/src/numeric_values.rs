//! B5 数值操作的借读值槽 ABI。

use crate::XiaoValue;

unsafe extern "C" {
    /// 执行 stdlib.decimal.parse，把拥有结果写入 out。
    ///
    /// # Safety
    /// 输入须为当前 Runtime 中有效且对齐的值槽，输出须独立且已初始化。
    pub fn xiao_runtime_decimal_parse(text: *const XiaoValue, out: *mut XiaoValue) -> i32;
    /// 执行 stdlib.decimal.from_lint，把拥有结果写入 out。
    ///
    /// # Safety
    /// 输入须为当前 Runtime 中有效且对齐的值槽，输出须独立且已初始化。
    pub fn xiao_runtime_decimal_from_lint(
        coefficient: *const XiaoValue,
        scale: *const XiaoValue,
        out: *mut XiaoValue,
    ) -> i32;
    /// 执行 stdlib.decimal.from_lfloat，把拥有结果写入 out。
    ///
    /// # Safety
    /// 输入须为当前 Runtime 中有效且对齐的值槽，输出须独立且已初始化。
    pub fn xiao_runtime_decimal_from_lfloat(value: *const XiaoValue, out: *mut XiaoValue) -> i32;
    /// 执行 stdlib.decimal.to_lfloat，把拥有结果写入 out。
    ///
    /// # Safety
    /// 输入须为当前 Runtime 中有效且对齐的值槽，输出须独立且已初始化。
    pub fn xiao_runtime_decimal_to_lfloat(value: *const XiaoValue, out: *mut XiaoValue) -> i32;
    /// 执行 stdlib.decimal.format，把拥有结果写入 out。
    ///
    /// # Safety
    /// 输入须为当前 Runtime 中有效且对齐的值槽，输出须独立且已初始化。
    pub fn xiao_runtime_decimal_format(value: *const XiaoValue, out: *mut XiaoValue) -> i32;
    /// 执行 stdlib.decimal.add，把拥有结果写入 out。
    ///
    /// # Safety
    /// 输入须为当前 Runtime 中有效且对齐的值槽，输出须独立且已初始化。
    pub fn xiao_runtime_decimal_add(
        left: *const XiaoValue,
        right: *const XiaoValue,
        out: *mut XiaoValue,
    ) -> i32;
    /// 执行 stdlib.decimal.sub，把拥有结果写入 out。
    ///
    /// # Safety
    /// 输入须为当前 Runtime 中有效且对齐的值槽，输出须独立且已初始化。
    pub fn xiao_runtime_decimal_sub(
        left: *const XiaoValue,
        right: *const XiaoValue,
        out: *mut XiaoValue,
    ) -> i32;
    /// 执行 stdlib.decimal.mul，把拥有结果写入 out。
    ///
    /// # Safety
    /// 输入须为当前 Runtime 中有效且对齐的值槽，输出须独立且已初始化。
    pub fn xiao_runtime_decimal_mul(
        left: *const XiaoValue,
        right: *const XiaoValue,
        out: *mut XiaoValue,
    ) -> i32;
    /// 执行 stdlib.decimal.div，把拥有结果写入 out。
    ///
    /// # Safety
    /// 输入须为当前 Runtime 中有效且对齐的值槽，输出须独立且已初始化。
    pub fn xiao_runtime_decimal_div(
        left: *const XiaoValue,
        right: *const XiaoValue,
        precision: *const XiaoValue,
        rounding: *const XiaoValue,
        out: *mut XiaoValue,
    ) -> i32;
    /// 执行 stdlib.decimal.round，把拥有结果写入 out。
    ///
    /// # Safety
    /// 输入须为当前 Runtime 中有效且对齐的值槽，输出须独立且已初始化。
    pub fn xiao_runtime_decimal_round(
        value: *const XiaoValue,
        precision: *const XiaoValue,
        rounding: *const XiaoValue,
        out: *mut XiaoValue,
    ) -> i32;
    /// 执行 stdlib.decimal.quantize，把拥有结果写入 out。
    ///
    /// # Safety
    /// 输入须为当前 Runtime 中有效且对齐的值槽，输出须独立且已初始化。
    pub fn xiao_runtime_decimal_quantize(
        value: *const XiaoValue,
        scale: *const XiaoValue,
        rounding: *const XiaoValue,
        out: *mut XiaoValue,
    ) -> i32;
    /// 执行 stdlib.decimal.compare，把拥有结果写入 out。
    ///
    /// # Safety
    /// 输入须为当前 Runtime 中有效且对齐的值槽，输出须独立且已初始化。
    pub fn xiao_runtime_decimal_compare(
        left: *const XiaoValue,
        right: *const XiaoValue,
        out: *mut XiaoValue,
    ) -> i32;
    /// 执行 stdlib.decimal.equal，把拥有结果写入 out。
    ///
    /// # Safety
    /// 输入须为当前 Runtime 中有效且对齐的值槽，输出须独立且已初始化。
    pub fn xiao_runtime_decimal_equal(
        left: *const XiaoValue,
        right: *const XiaoValue,
        out: *mut XiaoValue,
    ) -> i32;
    /// 执行 stdlib.decimal.hash，把拥有结果写入 out。
    ///
    /// # Safety
    /// 输入须为当前 Runtime 中有效且对齐的值槽，输出须独立且已初始化。
    pub fn xiao_runtime_decimal_hash(value: *const XiaoValue, out: *mut XiaoValue) -> i32;
    /// 执行 stdlib.fractions.make，把拥有结果写入 out。
    ///
    /// # Safety
    /// 输入须为当前 Runtime 中有效且对齐的值槽，输出须独立且已初始化。
    pub fn xiao_runtime_fractions_make(
        numerator: *const XiaoValue,
        denominator: *const XiaoValue,
        out: *mut XiaoValue,
    ) -> i32;
    /// 执行 stdlib.fractions.numerator，把拥有结果写入 out。
    ///
    /// # Safety
    /// 输入须为当前 Runtime 中有效且对齐的值槽，输出须独立且已初始化。
    pub fn xiao_runtime_fractions_numerator(value: *const XiaoValue, out: *mut XiaoValue) -> i32;
    /// 执行 stdlib.fractions.denominator，把拥有结果写入 out。
    ///
    /// # Safety
    /// 输入须为当前 Runtime 中有效且对齐的值槽，输出须独立且已初始化。
    pub fn xiao_runtime_fractions_denominator(value: *const XiaoValue, out: *mut XiaoValue) -> i32;
    /// 执行 stdlib.fractions.format，把拥有结果写入 out。
    ///
    /// # Safety
    /// 输入须为当前 Runtime 中有效且对齐的值槽，输出须独立且已初始化。
    pub fn xiao_runtime_fractions_format(value: *const XiaoValue, out: *mut XiaoValue) -> i32;
    /// 执行 stdlib.fractions.add，把拥有结果写入 out。
    ///
    /// # Safety
    /// 输入须为当前 Runtime 中有效且对齐的值槽，输出须独立且已初始化。
    pub fn xiao_runtime_fractions_add(
        left: *const XiaoValue,
        right: *const XiaoValue,
        out: *mut XiaoValue,
    ) -> i32;
    /// 执行 stdlib.fractions.sub，把拥有结果写入 out。
    ///
    /// # Safety
    /// 输入须为当前 Runtime 中有效且对齐的值槽，输出须独立且已初始化。
    pub fn xiao_runtime_fractions_sub(
        left: *const XiaoValue,
        right: *const XiaoValue,
        out: *mut XiaoValue,
    ) -> i32;
    /// 执行 stdlib.fractions.mul，把拥有结果写入 out。
    ///
    /// # Safety
    /// 输入须为当前 Runtime 中有效且对齐的值槽，输出须独立且已初始化。
    pub fn xiao_runtime_fractions_mul(
        left: *const XiaoValue,
        right: *const XiaoValue,
        out: *mut XiaoValue,
    ) -> i32;
    /// 执行 stdlib.fractions.div，把拥有结果写入 out。
    ///
    /// # Safety
    /// 输入须为当前 Runtime 中有效且对齐的值槽，输出须独立且已初始化。
    pub fn xiao_runtime_fractions_div(
        left: *const XiaoValue,
        right: *const XiaoValue,
        out: *mut XiaoValue,
    ) -> i32;
    /// 执行 stdlib.fractions.compare，把拥有结果写入 out。
    ///
    /// # Safety
    /// 输入须为当前 Runtime 中有效且对齐的值槽，输出须独立且已初始化。
    pub fn xiao_runtime_fractions_compare(
        left: *const XiaoValue,
        right: *const XiaoValue,
        out: *mut XiaoValue,
    ) -> i32;
    /// 执行 stdlib.fractions.from_decimal，把拥有结果写入 out。
    ///
    /// # Safety
    /// 输入须为当前 Runtime 中有效且对齐的值槽，输出须独立且已初始化。
    pub fn xiao_runtime_fractions_from_decimal(value: *const XiaoValue, out: *mut XiaoValue)
    -> i32;
    /// 执行 stdlib.fractions.to_decimal，把拥有结果写入 out。
    ///
    /// # Safety
    /// 输入须为当前 Runtime 中有效且对齐的值槽，输出须独立且已初始化。
    pub fn xiao_runtime_fractions_to_decimal(
        value: *const XiaoValue,
        precision: *const XiaoValue,
        rounding: *const XiaoValue,
        out: *mut XiaoValue,
    ) -> i32;
    /// 执行 stdlib.fractions.to_float_lossy，把拥有结果写入 out。
    ///
    /// # Safety
    /// 输入须为当前 Runtime 中有效且对齐的值槽，输出须独立且已初始化。
    pub fn xiao_runtime_fractions_to_float_lossy(
        value: *const XiaoValue,
        out: *mut XiaoValue,
    ) -> i32;
    /// 执行 stdlib.statistics.mean，把拥有结果写入 out。
    ///
    /// # Safety
    /// 输入须为当前 Runtime 中有效且对齐的值槽，输出须独立且已初始化。
    pub fn xiao_runtime_statistics_mean(values: *const XiaoValue, out: *mut XiaoValue) -> i32;
    /// 执行 stdlib.statistics.median，把拥有结果写入 out。
    ///
    /// # Safety
    /// 输入须为当前 Runtime 中有效且对齐的值槽，输出须独立且已初始化。
    pub fn xiao_runtime_statistics_median(values: *const XiaoValue, out: *mut XiaoValue) -> i32;
    /// 执行 stdlib.statistics.variance，把拥有结果写入 out。
    ///
    /// # Safety
    /// 输入须为当前 Runtime 中有效且对齐的值槽，输出须独立且已初始化。
    pub fn xiao_runtime_statistics_variance(
        values: *const XiaoValue,
        sample: *const XiaoValue,
        out: *mut XiaoValue,
    ) -> i32;
    /// 执行 stdlib.statistics.stddev，把拥有结果写入 out。
    ///
    /// # Safety
    /// 输入须为当前 Runtime 中有效且对齐的值槽，输出须独立且已初始化。
    pub fn xiao_runtime_statistics_stddev(
        values: *const XiaoValue,
        sample: *const XiaoValue,
        out: *mut XiaoValue,
    ) -> i32;
    /// 执行 stdlib.random.algorithm，把拥有结果写入 out。
    ///
    /// # Safety
    /// 输入须为当前 Runtime 中有效且对齐的值槽，输出须独立且已初始化。
    pub fn xiao_runtime_random_algorithm(out: *mut XiaoValue) -> i32;
    /// 执行 stdlib.random.seed，把拥有结果写入 out。
    ///
    /// # Safety
    /// 输入须为当前 Runtime 中有效且对齐的值槽，输出须独立且已初始化。
    pub fn xiao_runtime_random_seed_value(value: *const XiaoValue, out: *mut XiaoValue) -> i32;
    /// 执行 stdlib.random.next，把拥有结果写入 out。
    ///
    /// # Safety
    /// 输入须为当前 Runtime 中有效且对齐的值槽，输出须独立且已初始化。
    pub fn xiao_runtime_random_next(state: *const XiaoValue, out: *mut XiaoValue) -> i32;
    /// 执行 stdlib.random.uint64，把拥有结果写入 out。
    ///
    /// # Safety
    /// 输入须为当前 Runtime 中有效且对齐的值槽，输出须独立且已初始化。
    pub fn xiao_runtime_random_uint64(state: *const XiaoValue, out: *mut XiaoValue) -> i32;
    /// 执行 stdlib.random.unit_float，把拥有结果写入 out。
    ///
    /// # Safety
    /// 输入须为当前 Runtime 中有效且对齐的值槽，输出须独立且已初始化。
    pub fn xiao_runtime_random_unit_float(state: *const XiaoValue, out: *mut XiaoValue) -> i32;
}
