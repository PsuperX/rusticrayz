use crate::{
    aabb::AABB,
    color::Color,
    hittable::{HitRecord, Hittable},
    material::{Material, Scattered},
    ray::Ray,
    texture::{SolidColor, Texture},
    vectors::Dvec3Extensions,
};
use glam::DVec3;
use rand::{thread_rng, Rng};
use std::ops::Range;

const ENABLE_DEBUGGING: bool = false;

pub struct ConstantMedium<H, T>
where
    H: Hittable,
    T: Texture,
{
    boundary: H,
    neg_inv_density: f64,
    phase_function: Isotropic<T>,
}

impl<H: Hittable, T: Texture> ConstantMedium<H, T> {
    pub fn new(shape: H, density: f64, material: T) -> Self {
        Self {
            boundary: shape,
            neg_inv_density: -density.recip(),
            phase_function: Isotropic::new(material),
        }
    }
}

impl<H: Hittable> ConstantMedium<H, SolidColor> {
    pub fn with_color(shape: H, density: f64, material: Color) -> Self {
        Self {
            boundary: shape,
            neg_inv_density: -density.recip(),
            phase_function: Isotropic::with_color(material),
        }
    }
}

impl<H: Hittable, T: Texture> Hittable for ConstantMedium<H, T> {
    fn hit(&self, ray: &Ray, interval: &Range<f64>) -> Option<HitRecord> {
        let mut rng = thread_rng();
        let debugging = ENABLE_DEBUGGING && rng.gen::<f32>() < 0.00001;

        let mut rec1 = self
            .boundary
            .hit(ray, &(f64::NEG_INFINITY..f64::INFINITY))?;
        let mut rec2 = self
            .boundary
            .hit(ray, &((rec1.t + 0.0001)..f64::INFINITY))?;

        if debugging {
            println!("\nray_tmin={}, ray_tmax={}", rec1.t, rec2.t);
        }

        rec1.t = rec1.t.max(interval.start);
        rec2.t = rec2.t.min(interval.end);

        if rec1.t >= rec2.t {
            return None;
        }

        rec1.t = rec1.t.max(0.0);

        let ray_length = ray.dir.length();
        let distance_inside_boundary = (rec2.t - rec1.t) * ray_length;
        let hit_distance = self.neg_inv_density * rng.gen::<f64>().ln();

        if hit_distance > distance_inside_boundary {
            return None;
        }

        let t = rec1.t + hit_distance / ray_length;
        let point = ray.at(t);
        if debugging {
            println!("hit_distance={}", hit_distance);
            println!("rec.t={}", t);
            println!("rec.p={}", point);
        }

        Some(HitRecord::with_face_normal(
            point,
            DVec3::X,
            t,
            0.0,
            0.0,
            ray,
            &self.phase_function,
        ))
    }

    fn bounding_box(&self) -> &AABB {
        self.boundary.bounding_box()
    }
}

struct Isotropic<T>
where
    T: Texture,
{
    albedo: T,
}

impl<T> Isotropic<T>
where
    T: Texture,
{
    fn new(albedo: T) -> Self {
        Self { albedo }
    }
}

impl Isotropic<SolidColor> {
    pub fn with_color(albedo: Color) -> Self {
        Self {
            albedo: SolidColor::from(albedo),
        }
    }
}

impl<T: Texture> Material for Isotropic<T> {
    fn scatter(&self, _ray: &Ray, hit: &HitRecord) -> Option<Scattered> {
        let scattered = Ray::new(hit.point, DVec3::random_unit_vector());
        let attenuation = self.albedo.color(hit.u, hit.v, hit.point);

        Some(Scattered {
            ray: scattered,
            attenuation,
        })
    }
}
