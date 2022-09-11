#![no_std]
#![feature(slice_as_chunks)]

extern crate alloc;

pub mod math;

use {
	alloc::{boxed::Box, vec::Vec},
	core::ops::Deref,
};

pub use glam::Vec3;

#[derive(Clone, Copy, Default, Debug, PartialEq, PartialOrd)]
pub struct Rgb {
	pub r: f32,
	pub g: f32,
	pub b: f32,
}

impl Rgb {
	pub const fn new(r: f32, g: f32, b: f32) -> Self {
		Self { r, g, b }
	}

	fn from_vec(v: Vec3) -> Self {
		Self::new(v.x, v.y, v.z)
	}

	fn to_vec(self) -> Vec3 {
		Vec3::new(self.r, self.g, self.b)
	}
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Rgba8 {
	pub r: u8,
	pub g: u8,
	pub b: u8,
	pub a: u8,
}

impl Rgb {
	fn into_rgba8(self, a: u8) -> Rgba8 {
		Rgba8 {
			r: self.r.clamp(0., 255.) as _,
			g: self.g.clamp(0., 255.) as _,
			b: self.b.clamp(0., 255.) as _,
			a,
		}
	}
}

impl Rgba8 {
	fn into_vec(self) -> Vec3 {
		Vec3::new(self.r.into(), self.g.into(), self.b.into())
	}
}

#[derive(Default)]
pub struct Lighting {
	pub ambient: Rgb,
	pub diffuse: Rgb,
	pub specular: Rgb,
	pub reflection: u32,
	pub direction: Vec3,
}

#[derive(Default)]
pub struct Params {
	pub lighting: Lighting,
}

pub struct Texture {
	buf: Box<[u8]>,
	width: u16,
	height: u16,
}

impl Texture {
	pub fn width(&self) -> u16 {
		self.width
	}

	pub fn height(&self) -> u16 {
		self.height
	}

	pub fn as_pixels(&self) -> &[[u8; 4]] {
		self.buf.as_chunks::<4>().0
	}

	pub fn as_raw(&self) -> &[u8] {
		&self.buf
	}
}

pub struct NormalMap(Texture);

impl NormalMap {
	pub fn from_raw(buf: Vec<u8>, width: u16, height: u16) -> Self {
		assert!(buf.len() == usize::from(width) * usize::from(height) * 4);
		Self(Texture { buf: buf.into(), width, height })
	}

	pub fn apply_lighting(&self, params: &Params) -> Texture {
		let buf = self
			.0
			.buf
			.as_chunks::<4>()
			.0
			.iter()
			.map(|&[r, g, b, a]| {
				let p = Rgba8 { r, g, b, a };
				if p.a == 0 {
					return [0; 4];
				}

				// Convert to normalized vectors.
				let n = (p.into_vec() - Vec3::splat(127.5)) * (1. / 127.5);

				let dot = params.lighting.direction.dot(n);
				let cam = Vec3::new(0., 0., -1.);

				// Apply specular lighting
				let p_s = {
					let r = 2. * dot * n - params.lighting.direction;
					let rdot = r.dot(-cam);
					if rdot > 0. {
						let v = powi(rdot, params.lighting.reflection);
						params.lighting.specular.to_vec() * v
					} else {
						Vec3::ZERO
					}
				};
				let p_d = params.lighting.diffuse.to_vec() * dot;
				let p_a = params.lighting.ambient.to_vec();

				let p = Rgb::from_vec((p_s + p_d + p_a) * 255.0).into_rgba8(p.a);
				[p.r, p.g, p.b, p.a]
			})
			.flat_map(IntoIterator::into_iter)
			.collect();
		Texture { buf, width: self.0.width, height: self.0.height }
	}
}

impl Deref for NormalMap {
	type Target = Texture;

	fn deref(&self) -> &Self::Target {
		&self.0
	}
}

fn powi(mut x: f32, mut n: u32) -> f32 {
	let mut v = 1.;
	while n > 0 {
		if n & 1 != 0 {
			v *= x;
		}
		x *= x;
		n >>= 1;
	}
	v
}
