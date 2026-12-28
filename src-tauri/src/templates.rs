//! 内置糖果主题 Sculta-Pipe 示例模板：方便用户在未配置 LLM API Key 时
//! 直接体验 Sculta 建模、TresJS 3D 实时预览与多格式导出。

use crate::models::ModelTemplate;

/// 返回内置的 4 个经过语法验证的糖果主题示例模板
pub fn builtin_templates() -> Vec<ModelTemplate> {
    vec![
        ModelTemplate {
            id: "frosted-donut".to_string(),
            name_zh: "糖霜甜甜圈".to_string(),
            name_en: "Frosted Donut".to_string(),
            description_zh: "双层圆环搭配草莓糖霜与彩色糖针装饰".to_string(),
            description_en: "Two-tone ring pastry with strawberry glaze and sprinkles".to_string(),
            category: "dessert".to_string(),
            code: r#"units("mm")
# 甜甜圈蛋糕坯（焦糖暖黄）
dough = torus(32, 13, segs=48, rings=24) | move(0, 0, 13) | mat("dough", color=(0.88, 0.65, 0.38), roughness=0.72)

# 顶部草莓糖霜层
icing = torus(32, 13.8, segs=48, rings=24) | move(0, 0, 14.8) | cut(box(120, 120, 26, at=(0, 0, 1.5))) | mat("icing", color=(0.98, 0.45, 0.66), roughness=0.28)

# 彩色糖针环绕点缀
sprinkles_mint = [box(5, 1.8, 1.8, at=(31 * cos(i * 0.785), 31 * sin(i * 0.785), 27.6), rot=(0, 0, i * 45 + 22)) for i in range(8)]
sprinkle_set = sprinkles_mint | mat("mint", color=(0.30, 0.85, 0.76), roughness=0.32)
"#
            .to_string(),
        },
        ModelTemplate {
            id: "candy-box".to_string(),
            name_zh: "几何糖果盒".to_string(),
            name_en: "Geometric Candy Box".to_string(),
            description_zh: "带圆角倒角与镂空结构的马卡龙色收纳盒".to_string(),
            description_en: "Beveled macaron storage box with thin walls and lid".to_string(),
            category: "container".to_string(),
            code: r#"units("mm")
# 盒身主体（圆角 + 抽壳）
body = box(72, 54, 36, z0=0) | bevel(vertical, 6, segs=4) | shell(3.2, open_top=true) | mat("lavender", color=(0.74, 0.63, 0.96), roughness=0.38)

# 顶部装饰盖板与糖果圆钮
lid = box(74, 56, 6, z0=36) | bevel(vertical, 6, segs=4) | bevel(top_rim, 1.5, segs=3) | mat("cream", color=(1.0, 0.95, 0.88), roughness=0.35)
knob = sphere(6.5, segs=28, rings=16) | move(0, 0, 45) | mat("berry", color=(0.98, 0.42, 0.58), roughness=0.25)
"#
            .to_string(),
        },
        ModelTemplate {
            id: "candy-castle".to_string(),
            name_zh: "积木糖果城堡".to_string(),
            name_en: "Candy Block Castle".to_string(),
            description_zh: "由底座、四座圆塔与锥形糖果屋顶组成的微缩城堡".to_string(),
            description_en: "Miniature castle with base, corner towers and cone roofs".to_string(),
            category: "architecture".to_string(),
            code: r#"units("mm")
# 主堡体（奶油白）
keep = box(54, 42, 34, z0=0) | bevel(vertical, 2.5, segs=2) | mat("wall", color=(0.98, 0.92, 0.88), roughness=0.65)

# 四角塔楼（薄荷青）
tower = cyl(9, 46, segs=28, z0=0) | mat("tower", color=(0.56, 0.88, 0.82), roughness=0.5)
towers = [tower | move(sx * 27, sy * 21, 0) for sx in [-1, 1] for sy in [-1, 1]]

# 四座锥形糖霜屋顶（草莓粉）
roof = cone(12, 0.8, 22, segs=28, z0=46) | mat("roof", color=(0.97, 0.46, 0.65), roughness=0.35)
roofs = [roof | move(sx * 27, sy * 21, 0) for sx in [-1, 1] for sy in [-1, 1]]

# 拱形大门凹槽
gate_cut = box(14, 14, 20, at=(0, -22, 10))
keep = keep | cut(gate_cut)
"#
            .to_string(),
        },
        ModelTemplate {
            id: "candy-gear".to_string(),
            name_zh: "机械糖果齿轮".to_string(),
            name_en: "Mechanical Candy Gear".to_string(),
            description_zh: "带中心轴孔与倒角的参数化渐开线糖果齿轮".to_string(),
            description_en: "Parametric involute gear with bore and chamfered rim".to_string(),
            category: "mechanical".to_string(),
            code: r#"units("mm")
# 参数化主齿轮（蜜桃橙）
main_gear = gear(16, m=3.0, h=12, bore=8) | mat("peach", color=(1.0, 0.62, 0.44), roughness=0.3, metallic=0.18)

# 中心轴套环（薄荷绿）
hub = pipe(12, 8, 16, segs=32, z0=-2) | mat("hub_mint", color=(0.35, 0.84, 0.78), roughness=0.25, metallic=0.35)
"#
            .to_string(),
        },
    ]
}

/// 按模板 ID 查找单个模板
pub fn find_template(id: &str) -> Option<ModelTemplate> {
    builtin_templates().into_iter().find(|t| t.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_templates_have_unique_ids_and_non_empty_code() {
        let items = builtin_templates();
        assert!(items.len() >= 4);
        let mut ids = std::collections::HashSet::new();
        for item in items {
            assert!(ids.insert(item.id.clone()), "模板 ID 必须唯一");
            assert!(!item.name_zh.is_empty());
            assert!(!item.name_en.is_empty());
            assert!(!item.code.trim().is_empty());
        }
    }

    #[test]
    fn find_template_returns_expected_item() {
        let tpl = find_template("frosted-donut").expect("应找到糖霜甜甜圈模板");
        assert_eq!(tpl.name_zh, "糖霜甜甜圈");
        assert!(find_template("non-existent").is_none());
    }
}
