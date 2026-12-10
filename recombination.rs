use std::fmt::Write;
use std::fs;

fn main() -> std::io::Result<()> {
	let delta_n0: f64 = 1.0e15;	// cm^-3
	let tau_n: f64 = 1.0;		// μs

	let t_min = 0.0;
	let t_max = 7.0;
	let n_max = delta_n0;

	let left = 80.0;
	let top = 60.0;
	let width = 680.0;
	let height = 400.0;

	let x = |t: f64| left + (t - t_min) / (t_max - t_min) * width;
	let y = |n: f64| top + (n_max - n) / n_max * height;

	let mut svg = format!(
		r##"<svg xmlns="http://www.w3.org/2000/svg" width="800" height="530">
		<rect width="100%" height="100%" fill="white"/>
		<defs>
			<clipPath id="plot">
				<rect x="{left}" y="{top}" width="{width}" height="{height}"/>
			</clipPath>
		</defs>

		<g fill="none" stroke="black" stroke-width="1">
			<line x1="{left}" y1="{top}" x2="{left}" y2="{}"/>
			<line x1="{left}" y1="{}" x2="{}" y2="{}"/>
		</g>

		<g font-family="sans-serif" font-size="16">
			<text x="80" y="30">δn(0) = 10¹⁵ cm⁻³, τₙ = 1 μs</text>
			<text x="390" y="510">Time t (μs)</text>
			<text x="30" y="55">δn (10¹⁵ cm⁻³)</text>
		</g>
		"##,
		top + height,
		top + height,
		left + width,
		top + height,
	);

	// 가로축
	for i in 0..=7 {
		let t = t_min + i as f64;
		let px = x(t);
		let bottom = top + height;

		write!(
			svg,
			r##"<line x1="{px}" y1="{bottom}" x2="{px}" y2="{}" stroke="black"/>
			<text x="{px}" y="{}" text-anchor="middle"
				font-family="sans-serif" font-size="14">{t:.0}</text>"##,
			bottom + 5.0,
			bottom + 22.0,
		)
		.unwrap();
	}

	// 세로축
	for i in 0..=5 {
		let n = n_max * i as f64 / 5.0;
		let py = y(n);

		write!(
			svg,
			r##"<line x1="{}" y1="{py}" x2="{left}" y2="{py}" stroke="black"/>
			<text x="{}" y="{}" text-anchor="end"
				font-family="sans-serif" font-size="14">{:.1}</text>"##,
			left - 5.0,
			left - 10.0,
			py + 5.0,
			n / 1.0e15,
		)
		.unwrap();
	}

	let mut decay_points = String::new();

	for i in 0..=1000 {
		let t = t_min + (t_max - t_min) * i as f64 / 1000.0;

		let delta_n = delta_n0 * (-t / tau_n).exp();

		write!(decay_points, "{:.2},{:.2} ", x(t), y(delta_n)).unwrap();
	}

	write!(
		svg,
		r##"
		<g clip-path="url(#plot)" fill="none" stroke="black" stroke-width="2">
			<polyline points="{decay_points}"/>
		</g>

		<g fill="none" stroke-width="2">
			<line x1="340" y1="25" x2="370" y2="25" stroke="black"/>
		</g>

		<g font-family="sans-serif" font-size="14">
			<text x="380" y="30">Excess electrons</text>
		</g>
		</svg>
		"##
	)
	.unwrap();

	fs::write("carrier_recombination.svg", svg)?;
	println!("carrier_recombination.svg 생성 완료");

	Ok(())
}