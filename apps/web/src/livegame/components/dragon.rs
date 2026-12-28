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
                    {row(dragons.ally.earth, dragons.enemy.earth, DragonImage::Earth)}
                    {row(dragons.ally.fire, dragons.enemy.fire, DragonImage::Fire)}
                    {row(dragons.ally.water, dragons.enemy.water, DragonImage::Ocean)}
                    {row(dragons.ally.chemtech, dragons.enemy.chemtech, DragonImage::Chemtech)}
                </tbody>
            </table>
        </div>
    }
}
