use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
	low: Point2,
	high: Point2,
}

impl Rect {
	/// `a` and `b` are *inclusive*.
	pub fn from_points(a: Point2, b: Point2) -> Self {
		Self {
			low: Point2::new(a.x.min(b.x), a.y.min(b.y)),
			high: Point2::new(a.x.max(b.x), a.y.max(b.y)),
		}
	}

	pub fn from_size(low: Point2, size: Size) -> Self {
		Self { low, high: low + size.into_vec() - Vec2::ONE }
	}

	pub fn from_ranges(x: RangeInclusive<u32>, y: RangeInclusive<u32>) -> Self {
		Self {
			low: Point2::new(*x.start(), *y.start()),
			high: Point2::new(*x.end(), *y.end()),
		}
	}

	/// Low point is *inclusive*.
	pub const fn low(&self) -> Point2 {
		self.low
	}

	/// High point is *inclusive*.
	pub const fn high(&self) -> Point2 {
		self.high
	}

	pub fn size(&self) -> Size {
		let Vec2 { x, y } = self.high - self.low + Vec2::ONE;
		Size::new(x as _, y as _)
	}

	pub fn area(&self) -> u64 {
		self.size().area()
	}

	pub const fn x(&self) -> RangeInclusive<u32> {
		self.low.x..=self.high.x
	}

	pub const fn y(&self) -> RangeInclusive<u32> {
		self.low.y..=self.high.y
	}

	pub fn contains(&self, point: Point2) -> bool {
		self.x().contains(&point.x) && self.y().contains(&point.y)
	}

	/// Try to place a [`Rect`] in this [`Rect`]'s local space in this parent's local space.
	pub fn calc_global_pos(&self, rect: Rect) -> Option<Rect> {
		self.contains(self.low() + rect.high().into_vec())
			.then(|| Self::from_size(self.low() + rect.low().into_vec(), rect.size()))
	}
}
