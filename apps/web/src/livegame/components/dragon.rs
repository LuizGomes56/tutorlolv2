use crate::components::image::{DragonImage, Image, ImageType, OtherImage};
use math::model::Dragons;
use yew::{html::IntoPropValue, prelude::*};

#[derive(PartialEq, Properties)]
pub struct DragonDisplayProps {
    pub dragons: Dragons,
}

#[component]
pub fn DragonDisplay(props: &DragonDisplayProps) -> Html {
    let DragonDisplayProps { dragons } = props;

    fn row(va: impl IntoPropValue<Html>, ve: impl IntoPropValue<Html>, image: DragonImage) -> Html {
        html! {
            <tr>
                <td class={classes!("w-10")}>
                    <Image src={ImageType::Other(OtherImage::Dragon(image))} />
                </td>
                <td>{va}</td>
                <td>{ve}</td>
            </tr>
        }
    }

    html! {
        <div class={classes!("box", "overflow-auto")}>
            <table class={classes!("data-table")}>
                <thead>
                    <tr>
                        <th />
                        <th>{"Allies"}</th>
                        <th>
                            <span class={classes!("pr-2")}>
                                {"Enemies"}
                            </span>
                        </th>
                    </tr>
                </thead>
                <tbody>
                    {row(dragons.ally_earth_dragons, dragons.enemy_earth_dragons, DragonImage::Earth)}
                    {row(dragons.ally_fire_dragons, dragons.enemy_fire_dragons, DragonImage::Fire)}
                    {row(dragons.ally_water_dragons, dragons.enemy_water_dragons, DragonImage::Ocean)}
                    {row(dragons.ally_chemtech_dragons, dragons.enemy_chemtech_dragons, DragonImage::Chemtech)}
                </tbody>
            </table>
        </div>
    }
}
