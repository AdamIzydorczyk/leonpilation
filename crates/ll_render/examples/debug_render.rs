use ll_render::{Camera, Renderer, Sprite};
fn main() {
    let mut r = pollster::block_on(Renderer::new()).unwrap();
    let target = r.create_render_target("dbg", 64, 32);
    let mut px = vec![0u8; 4 * 4 * 4];
    for y in 0..4u32 { for x in 0..4u32 {
        let i = ((y * 4 + x) as usize) * 4;
        if (x + y) % 2 == 0 { px[i..i+4].copy_from_slice(&[255,0,255,255]); }
    }}
    let tex = r.upload_rgba("checker", 4, 4, &px);
    let s = Sprite::anchored(tex, [0,0,4,4], [2,2], 40.0, 20.0, true);
    println!("dst rect: {:?}", s.dst);
    r.draw(&target, &Camera::new(0.0,0.0,64.0,32.0), &[s]);
    let out = r.read_rgba(&target).unwrap();
    for y in 16..23 {
        let row: String = (34..46).map(|x| { let i=((y*64+x) as usize)*4; if out[i+3]>0 {'#'} else {'.'} }).collect();
        println!("y={y:2}  {row}");
    }
}
