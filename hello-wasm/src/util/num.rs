use std::convert::TryInto;

/// Following instructions for the bit format binary64 in the standard
/// (754-2008 - IEEE Standard for Floating-Point Arithmetic).
/// binary64 is f64 according to the rust reference.
#[derive(Debug)]
pub enum DecodedF64Value {
    Nan,
    NegInf,
    PosInf,
    /// significand is 52 bits. biased_exp is 11 bits. 
    /// s is (-1)^s, interpreted as {0, 1}.
    /// - let E be biased_exp and T be significand in:
    ///     - The representation r = (s, E - bias, 1 + 2^{1 - p} * T)
    ///     - The value v = (-1)^s * 2^{E - bias} * (1 + 2^{1 - p} * T)
    Norm{ s: bool, biased_exp: i32, significand: u64 },

    /// significand is 52 bits.
    /// s is (-1)^s, interpreted as {0, 1}.
    /// - let T be significand in:
    ///     - The representation r = (s, emin, 2^{1 - p} * T)
    SubNorm{ s: bool, significand: u64 },
    PosZero,
    NegZero,
}

impl From<f64> for DecodedF64Value {
    fn from(value: f64) -> Self {
        // First, get the bits.
        let bits = value.to_bits();

        let t = 52;
        let w = 11;
        // let bias = 1023;
        // let p = 53;

        // These corresponsd to f64::MAN_MASK, f64::EXP_MASK, f64::SIGN_MASK

        let significand = bits & 0xF_FFFF_FFFF_FFFF; // starting 52 bits
        let biased_exp = (bits >> t) & 0x7FF; // 11 bits starting from bit 52
        let sign = bits >> 63;

        // println!("(From<f64> for DecodedF64Value)");
        // println!("v: {value}");
        // println!("B: 0x{bits:X}");
        // println!("T: 0x{significand:X}");
        // println!("E: 0x{biased_exp:X}");
        // println!("S: 0x{sign:X}");
        // println!("(/ From<f64> for DecodedF64Value)");

        /// TODO: rewrite with shift
        if biased_exp == 2u64.pow(w) - 1 {
            if significand == 0 {
                if sign == 0 {
                    DecodedF64Value::PosInf
                } else {
                    DecodedF64Value::NegInf
                }
            } else {
                DecodedF64Value::Nan
            }
        } else {
            if biased_exp == 0 {
                if significand == 0 {
                    if sign == 0 {
                        DecodedF64Value::PosZero
                    } else {
                        DecodedF64Value::NegZero
                    }
                } else {
                    DecodedF64Value::SubNorm { s: sign != 0, significand }
                }
            } else {
                // it's a 11-bit integer, this definitely fits in i32.
                let e: i32 = biased_exp.try_into().expect("unreachable");
                DecodedF64Value::Norm { s: sign != 0, biased_exp: e, significand }
            }
        }
    }
}

impl From<DecodedF64Value> for f64 {
    fn from(value: DecodedF64Value) -> Self {
        let bias = 1023i32;
        let p = 53;
        let emax = 1023;
        let emin = 1 - emax;

        match value {
            DecodedF64Value::Nan => f64::NAN,
            DecodedF64Value::NegInf => f64::NEG_INFINITY,
            DecodedF64Value::PosInf => f64::INFINITY,
            DecodedF64Value::Norm { s, biased_exp, significand } => {
                let s_ = if s {-1.0f64} else {1.0f64};

                let v = s_ 
                    * 2.0f64.powi(biased_exp - bias) 
                    * (1.0f64 + 2.0f64.powi(1 - p) * (significand as f64));

                v
            },
            DecodedF64Value::SubNorm { s, significand } => {
                let s_ = if s {-1.0f64} else {1.0f64};

                let v = s_ 
                    * 2.0f64.powi(emin) 
                    * (0.0f64 + 2.0f64.powi(1 - p) * (significand as f64));

                v
            },
            DecodedF64Value::PosZero => 0.0f64,
            DecodedF64Value::NegZero => -0.0f64,
        }
    }
}

pub fn try_convert_f64_to_i64(value: f64) -> Option<i64> {
    let decoded: DecodedF64Value = value.into();

    let bias = 1023;
    let p = 53;
    // let emax = 1023i32;
    // let emin = 1 - emax;

    // v = (-1)^S * (2^{E-bias} + 2^{1 - p + E - bias} * T) <->

    println!("value: {value:?}");
    println!("decoded: {decoded:?}");

    match decoded {
        DecodedF64Value::Nan => None,
        DecodedF64Value::NegInf => None,
        DecodedF64Value::PosInf => None,
        DecodedF64Value::Norm { s, biased_exp, significand } => {
            let s_ = if s {-1} else {1};

            // v = (-1)^S * 2^{E-bias} * (1 + 2^{1 - p} * T) <->
            // v = (-1)^S * (2^{E-bias} + 2^{E-bias} * 2^{1 - p} * T) <->
            // v = (-1)^S * (2^{E-bias} + 2^{1 - p + E - bias} * T)

            println!("s_:             {s_}");
            println!("E:              0x{biased_exp:X}");
            println!("T:              0x{significand:X}");

            let e_min_bias = biased_exp - bias;
            let a = 1i32 - (p as i32) + e_min_bias;

            /// TODO: rewrite with shifts instead
            if e_min_bias >= 0 {
                let pow1 = 2u64.pow(e_min_bias as u32);
                println!("E - bias:       {e_min_bias}");
                println!("2^{{E - bias}}:   0x{pow1:X}");
            } else {
                let pow1 = 2u64.pow((- e_min_bias) as u32);
                let neg = - e_min_bias;
                println!("bias - E:       {neg}");
                println!("2^{{bias - E}}: 0x{pow1:X}");
            }

            if a >= 0 {
                println!("a:              {a}");
                let pow2 = 2u64.pow(a as u32);
                println!("2^a:            0x{pow2:x}");
                let rem = significand % 2u64.pow(a as u32);
                let div = significand / 2u64.pow(a as u32);
                println!("rem:            {rem}");
                println!("div:            {div}");
            } else {
                let neg = -a;
                println!("-a:             {neg}");
                let pow2 = 2u64.pow((- a) as u32);
                println!("2^a:            0x{pow2:x}");
                let rem = significand % 2u64.pow(neg as u32);
                let div = significand / 2u64.pow(neg as u32);
                println!("rem:            {rem}");
                println!("div:            {div}");
            }

            if a >= 0 {
                // T can be any multiple of 1, since there are no fractions
                let result_i28 = s_ * (2i128.pow(e_min_bias as u32) + 2i128.pow(a as u32) * significand as i128);

                if result_i28 < i64::MAX.into() {
                    Some(result_i28 as i64)
                } else {
                    None
                }
            } else {
                if e_min_bias >= 0 {
                    // We know t_mult must be negative
                    let neg_a: u32 = (- a).try_into().expect("unreachable");

                    if significand % 2u64.pow(neg_a) == 0 {
                        // Since we are a multiple of 2^{neg_a}, then
                        // let T = (2^{-a} * multiple) in
                        // v = (-1)^S * (2^{E-bias} + 2^{1 - p + E - bias} * T) <->
                        // v = (-1)^S * (2^{E-bias} + 2^a * (2^{-a} * multiple)) <->
                        // v = (-1)^S * (2^{E-bias} + multiple)

                        let multiple = significand as i64 / 2u64.pow(neg_a) as i64 ;


                        let result = s_ as i64 * (2i64.pow(e_min_bias as u32) + multiple);

                        Some(result)
                    } else {
                        // Can't eliminate fraction 2^a
                        None
                    }
                } else {
                    // 2^{E-bias} will always be a fraction, no matter our choice of T
                    None
                }
            }
        },
        DecodedF64Value::SubNorm { s, significand } => {
            // v = (-1)^S * 2^emin * (2^{1-p} * T)

            let s_ = if s {-1} else {1};

            // T must be a multiple of both 2^{-emin} and 2^{p-1} for this not to be a fraction
            let mult = 2u64.pow(p - 1) * 2u64.pow(1022);

            if significand % mult == 0 {
                // let T = 2^{-emin} * 2^{p-1} * multiple in
                // v = (-1)^S * 2^emin * (2^{1-p} * T) <->
                // v = (-1)^S * 2^emin * (2^{1-p} * (2^{-emin} * 2^{p-1} * multiple)) <->
                // v = (-1)^S *                                            multiple <->

                let multiple = significand as i64 / mult as i64;

                Some(s_ * multiple)
            } else {
                // No way to eliminate the fraction 2^{-emin} * 2^{1-p}
                None
            }
        },
        DecodedF64Value::PosZero => Some(0i64),
        DecodedF64Value::NegZero => Some(0i64),
    }

}

pub fn try_convert_f64_to_u64(value: f64) -> Option<u64> {
    let value_i64 = try_convert_f64_to_i64(value)?;

    if value_i64 < 0 {
        None
    } else {
        Some(value_i64 as u64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;


    mod f64_to_from_decoded_f64_value_tests {
        use super::*;

        #[test]
        fn test_inverse() {
            fn do_test(v: f64) {
                let v_: f64 = From::<DecodedF64Value>::from(From::<f64>::from(v));
                if !(v.is_nan() && v_.is_nan()) {
                    assert_eq!(v_, v);
                }
            }

            do_test(f64::NAN);
            do_test(-0.0f64);
            do_test(0.0f64);
            do_test(f64::NEG_INFINITY);
            do_test(f64::INFINITY);
            do_test(f64::MIN);
            do_test(f64::MIN_POSITIVE);
            do_test(f64::MAX);
            do_test(1.5);
            do_test(3.0);
            do_test(0.034);
        }
    }

    mod try_convert_f64_to_u64_tests {
        use super::*;

        #[test]
        fn test() {
            fn do_test_exact(value: i64) {
                println!("\ninput: 0x{value:x}");
                assert_eq!(try_convert_f64_to_i64(value as f64), Some(value));
            }

            fn do_test_none(value: i64) {
                println!("\ninput: 0x{value:x}");
                assert_eq!(try_convert_f64_to_i64(value as f64), None);
            }

            fn do_test_approx(value_in: i64, value_out: i64) {
                println!("\nvalue_in: 0x{value_in:x}, value_out: 0x{value_out:x}");
                assert_eq!(try_convert_f64_to_i64(value_in as f64), Some(value_out));
            }

            fn do_test_float(f64_in: f64, i64_out: i64) {
                println!("\nf64_in: 0x{f64_in}, i64_out: {i64_out}");
                assert_eq!(try_convert_f64_to_i64(f64_in), Some(i64_out));
            }

            fn do_test_float_none(f64_in: f64) {
                println!("\nf64_in: 0x{f64_in}");
                assert_eq!(try_convert_f64_to_i64(f64_in), None);
            }

            // The former would incur a precision loss and should be avoided, the latter is represented exactly.
            // python3: E = 0x43D; hex(2 ** (E - 1023) + 2 ** (1 - 53 + E - 1023) * 0xFFFFFFFFFFFFE)
            do_test_approx(0x7ffffffffffff801i64, 0x7ffffffffffff800i64);
            do_test_exact(0x7ffffffffffff800i64);
            assert_eq!((0x7ffffffffffff801i64 as f64), (0x7ffffffffffff800i64 as f64));

            // python3: E = 0x43C; hex(2 ** (E - 1023) + 2 ** (1 - 53 + E - 1023) * 0xFFFFFFFFFFFFE)
            do_test_approx(0x3ffffffffffffc01i64, 0x3ffffffffffffc00i64);
            do_test_exact(0x3ffffffffffffc00i64);

            // python3: E = 0x43D; hex(2 ** (E - 1023) + 2 ** (1 - 53 + E - 1023) * 0xFFFFFFFFFFFFF)
            do_test_approx(0x7ffffffffffffc01i64, 0x7ffffffffffffc00i64);
            do_test_exact(0x7ffffffffffffc00i64);

            // regression, last value not to overflow multiplication
            do_test_approx(0x7ffffffffffffdffi64, 0x7ffffffffffffc00i64);

            // regression, it overflowed here, but not at - 0x200.
            do_test_none(i64::MAX - 0x1ff);

            do_test_float(0.0, 0i64);
            do_test_float(-0.0,0i64);
            do_test_float(1.0, 1i64);
            do_test_float(-1.0,-1i64);
            do_test_float(3.0, 3i64);
            do_test_none(i64::MAX);
            do_test_float_none(9.5);
            do_test_float_none(f64::NAN);
            do_test_float_none(f64::NEG_INFINITY);
            do_test_float_none(f64::INFINITY);

            for i in 0i64..100i64 {
                do_test_exact(i);
            }

        }
    }
}