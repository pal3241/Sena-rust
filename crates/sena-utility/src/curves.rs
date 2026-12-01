//! Response curves for utility AI.

/// Trait for response curves.
pub trait ResponseCurve: Send + Sync {
    fn name(&self) -> &str;
    fn transform(&self, input: f32) -> f32;
    fn derivative(&self, input: f32) -> f32;
}

/// Linear response curve.
pub struct LinearCurve {
    slope: f32,
    intercept: f32,
}

impl LinearCurve {
    pub fn new() -> Self {
        Self { slope: 1.0, intercept: 0.0 }
    }

    pub fn with_params(slope: f32, intercept: f32) -> Self {
        Self { slope, intercept }
    }
}

impl ResponseCurve for LinearCurve {
    fn name(&self) -> &str { "linear" }
    fn transform(&self, input: f32) -> f32 {
        (self.slope * input + self.intercept).clamp(0.0, 1.0)
    }
    fn derivative(&self, _input: f32) -> f32 {
        self.slope
    }
}

/// Exponential response curve.
pub struct ExponentialCurve {
    exponent: f32,
    scale: f32,
}

impl ExponentialCurve {
    pub fn new(exponent: f32) -> Self {
        Self { exponent, scale: 1.0 }
    }

    pub fn with_params(exponent: f32, scale: f32) -> Self {
        Self { exponent, scale }
    }
}

impl ResponseCurve for ExponentialCurve {
    fn name(&self) -> &str { "exponential" }
    fn transform(&self, input: f32) -> f32 {
        (self.scale * input.powf(self.exponent)).clamp(0.0, 1.0)
    }
    fn derivative(&self, input: f32) -> f32 {
        if input <= 0.0 { 0.0 } else { self.scale * self.exponent * input.powf(self.exponent - 1.0) }
    }
}

/// Logistic (sigmoid) response curve.
pub struct LogisticCurve {
    steepness: f32,
    midpoint: f32,
}

impl LogisticCurve {
    pub fn new(steepness: f32, midpoint: f32) -> Self {
        Self { steepness, midpoint }
    }
}

impl ResponseCurve for LogisticCurve {
    fn name(&self) -> &str { "logistic" }
    fn transform(&self, input: f32) -> f32 {
        let x = self.steepness * (input - self.midpoint);
        1.0 / (1.0 + (-x).exp())
    }
    fn derivative(&self, input: f32) -> f32 {
        let t = self.transform(input);
        self.steepness * t * (1.0 - t)
    }
}

/// Polynomial response curve.
pub struct PolynomialCurve {
    coefficients: Vec<f32>,
}

impl PolynomialCurve {
    pub fn new(coefficients: Vec<f32>) -> Self {
        Self { coefficients }
    }
}

impl ResponseCurve for PolynomialCurve {
    fn name(&self) -> &str { "polynomial" }
    fn transform(&self, input: f32) -> f32 {
        let mut result = 0.0;
        let mut x_pow = 1.0;
        for &coeff in &self.coefficients {
            result += coeff * x_pow;
            x_pow *= input;
        }
        result.clamp(0.0, 1.0)
    }
    fn derivative(&self, input: f32) -> f32 {
        let mut result = 0.0;
        let mut x_pow = 1.0;
        for (i, &coeff) in self.coefficients.iter().enumerate().skip(1) {
            result += coeff * i as f32 * x_pow;
            x_pow *= input;
        }
        result
    }
}

/// Step response curve.
pub struct StepCurve {
    threshold: f32,
    low_value: f32,
    high_value: f32,
}

impl StepCurve {
    pub fn new(threshold: f32, low_value: f32, high_value: f32) -> Self {
        Self { threshold, low_value, high_value }
    }
}

impl ResponseCurve for StepCurve {
    fn name(&self) -> &str { "step" }
    fn transform(&self, input: f32) -> f32 {
        if input >= self.threshold { self.high_value } else { self.low_value }
    }
    fn derivative(&self, _input: f32) -> f32 { 0.0 }
}

/// Composite curve combining multiple curves.
pub struct CompositeCurve {
    curves: Vec<(Box<dyn ResponseCurve>, f32)>, // (curve, weight)
}

impl CompositeCurve {
    pub fn new() -> Self {
        Self { curves: Vec::new() }
    }

    pub fn add_curve(mut self, curve: Box<dyn ResponseCurve>, weight: f32) -> Self {
        self.curves.push((curve, weight));
        self
    }
}

impl ResponseCurve for CompositeCurve {
    fn name(&self) -> &str { "composite" }
    fn transform(&self, input: f32) -> f32 {
        let mut sum = 0.0;
        let mut weight_sum = 0.0;
        for (curve, weight) in &self.curves {
            sum += curve.transform(input) * weight;
            weight_sum += weight;
        }
        if weight_sum > 0.0 {
            (sum / weight_sum).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }
    fn derivative(&self, input: f32) -> f32 {
        let mut sum = 0.0;
        let mut weight_sum = 0.0;
        for (curve, weight) in &self.curves {
            sum += curve.derivative(input) * weight;
            weight_sum += weight;
        }
        if weight_sum > 0.0 { sum / weight_sum } else { 0.0 }
    }
}

impl Default for CompositeCurve {
    fn default() -> Self {
        Self::new()
    }
}