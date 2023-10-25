use glam::{dvec3, DVec3};
use itertools::Itertools;
use rand::{thread_rng, Rng};
use rusticrayz::{
    bvh::Bvh,
    camera::{Camera, CameraSettings},
    hittable::{Hittable, HittableList, RotateY, Translate},
    material::*,
    shapes::{ConstantMedium, Quad, QuadBox, Sphere},
    texture::{ImageTexture, NoiseTexture},
};
use std::{io, sync::Arc};

fn main() -> io::Result<()> {
    let mut world: Vec<Box<dyn Hittable + Sync>> = vec![];
    let mut rng = thread_rng();

    let ground = Arc::new(Lambertian::from_color(dvec3(0.48, 0.83, 0.53)));

    let boxes_per_side = 20;
    for (i, j) in (0..boxes_per_side).cartesian_product(0..boxes_per_side) {
        let w = 100.0;
        let x0 = -1000.0 + i as f64 * w;
        let z0 = -1000.0 + j as f64 * w;
        let y0 = 0.0;
        let x1 = x0 + w;
        let y1 = rng.gen_range(1.0..101.0);
        let z1 = z0 + w;

        world.push(Box::new(QuadBox::new(
            dvec3(x0, y0, z0),
            dvec3(x1, y1, z1),
            ground.clone(),
        )));
    }

    let light = Arc::new(DiffuseLight::from_color(dvec3(7.0, 7.0, 7.0)));
    world.push(Box::new(Quad::new(
        dvec3(123.0, 554.0, 147.0),
        dvec3(300.0, 0.0, 0.0),
        dvec3(0.0, 0.0, 265.0),
        light,
    )));

    let center = dvec3(400.0, 400.0, 200.0);
    let sphere_material = Arc::new(Lambertian::from_color(dvec3(0.7, 0.3, 0.1)));
    world.push(Box::new(Sphere::new(center, 50.0, sphere_material)));

    let dielectric = Arc::new(Dielectric::new(1.5));
    world.push(Box::new(Sphere::new(
        dvec3(260.0, 150.0, 45.0),
        50.0,
        dielectric.clone(),
    )));
    world.push(Box::new(Sphere::new(
        dvec3(0.0, 150.0, 145.0),
        50.0,
        Arc::new(Metallic::new(dvec3(0.8, 0.8, 0.9), 1.0)),
    )));

    let boundary = Sphere::new(dvec3(360.0, 150.0, 145.0), 70.0, dielectric.clone());
    world.push(Box::new(boundary.clone()));
    world.push(Box::new(ConstantMedium::with_color(
        boundary,
        0.2,
        dvec3(0.2, 0.4, 0.9),
    )));
    let boundary = Sphere::new(dvec3(0.0, 0.0, 0.0), 5000.0, dielectric);
    world.push(Box::new(ConstantMedium::with_color(
        boundary,
        0.0001,
        dvec3(1.0, 1.0, 1.0),
    )));

    let earth_texture = ImageTexture::load_image("assets/earth.jpg").unwrap();
    let emat = Arc::new(Lambertian::new(earth_texture));
    world.push(Box::new(Sphere::new(
        dvec3(400.0, 200.0, 400.0),
        100.0,
        emat,
    )));
    let pertext = NoiseTexture::new(0.1, 0);
    world.push(Box::new(Sphere::new(
        dvec3(220.0, 280.0, 300.0),
        80.0,
        Arc::new(Lambertian::new(pertext)),
    )));

    let mut boxes2 = HittableList::<Box<dyn Hittable + Sync>>::new();
    let white = Arc::new(Lambertian::from_color(dvec3(0.73, 0.73, 0.73)));
    let ns = 1000;
    for _ in 0..ns {
        boxes2.add(Box::new(Sphere::new(
            dvec3(
                rng.gen_range(0.0..165.0),
                rng.gen_range(0.0..165.0),
                rng.gen_range(0.0..165.0),
            ),
            10.0,
            white.clone(),
        )));
    }

    world.push(Box::new(Translate::new(
        RotateY::new(boxes2, 15.0),
        dvec3(-100.0, 270.0, 395.0),
    )));

    let world = Bvh::new(world);
    let camera = Camera::new(CameraSettings {
        image_width: 400,
        aspect_ratio: 1.,
        samples_per_pixel: 550,
        max_depth: 4,
        background: Some(DVec3::ZERO),
        look_from: Some(dvec3(478.0, 278.0, -600.0)),
        look_at: Some(dvec3(278.0, 278.0, 0.0)),
        view_up: Some(DVec3::Y),
        vfov: Some(40.),
        defocus_angle: Some(0.0),
        focus_dist: Some(10.),
    });
    camera.render_to_disk(&world)?;
    Ok(())
}
