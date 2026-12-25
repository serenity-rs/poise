use poise::serenity_prelude as serenity;
use poise::serenity_prelude::small_fixed_array::{FixedArray, FixedString};

use crate::{Data, Error};

// The `Modal` derive supports all available modal components (V2). See the docs for details.
#[derive(Debug, poise::Modal)]
#[name = "My Modal"]
struct MyModal {
    #[name = "Text Input"]
    #[description = "This is a text input."]
    #[placeholder = "Your text"]
    text: FixedString<u16>,
    #[name = "Paragraph Input"]
    #[description = "This is a multi-line text input."]
    #[placeholder = "Your long text"]
    #[paragraph]
    paragraph: Option<FixedString<u16>>,
    #[name = "String Select"]
    #[string_select("Option 1", "Option 2", "Option 3")]
    #[string_select_emojis("1️⃣", "2️⃣", "3️⃣")]
    #[string_select_descriptions(
        "This is the first option.",
        "This is the second option.",
        "This is the third option."
    )]
    string_select: FixedArray<String>,
    #[name = "Radio Group"]
    #[radio_group("Option 1", "Option 2")]
    #[radio_group_descriptions("This is the first option.", "This is the second option.")]
    radio_group: Option<FixedString>,
    #[name = "Checkbox"]
    #[checkbox]
    checkbox: bool,
}

/// A fancy modal
///
/// Demonstrates the use of the `Modal` trait.
#[poise::command(slash_command)]
pub async fn modal(ctx: poise::ApplicationContext<'_, Data, Error>) -> Result<(), Error> {
    use poise::Modal as _;

    let data = MyModal::execute(ctx).await?;
    println!("Got data: {data:?}");

    Ok(())
}

/// A fancy modal with defaults
///
/// Demonstrates the use of the `Modal` trait with defaults.
#[poise::command(slash_command)]
pub async fn modal_with_defaults(
    ctx: poise::ApplicationContext<'_, Data, Error>,
) -> Result<(), Error> {
    use poise::Modal as _;

    // Execute the modal with the provided defaults.
    let data = MyModal::execute_with_defaults(ctx, MyModal {
        text: FixedString::from_static_trunc("My text"),
        paragraph: Some(FixedString::from_static_trunc("My long text")),
        string_select: FixedArray::from_vec_trunc(vec!["Option 1".to_owned()]),
        radio_group: None,
        checkbox: true,
    })
    .await?;
    println!("Got data: {data:?}");

    Ok(())
}

/// A button that opens a fancy modal
///
/// Demonstrates the use of the `Modal` trait with component interactions.
///
/// Works with both slash and prefix commands.
#[poise::command(prefix_command, slash_command)]
pub async fn component_modal(ctx: crate::Context<'_>) -> Result<(), Error> {
    // Poise also supports message components V2, so let's put our text and button inside of a
    // section instead of using an action row legacy component.
    let text = serenity::CreateTextDisplay::new("Click the button to open the modal");
    let section_component = [serenity::CreateSectionComponent::TextDisplay(text)];
    let button = serenity::CreateSectionAccessory::Button(
        serenity::CreateButton::new("open_modal")
            .label("Open modal")
            .style(poise::serenity_prelude::ButtonStyle::Success),
    );
    let section = serenity::CreateSection::new(&section_component, button);
    // We'll put the section inside of a container to make it look even fancier.
    let container = [serenity::CreateContainerComponent::Section(section)];
    let components =
        [serenity::CreateComponent::Container(serenity::CreateContainer::new(&container))];
    let reply = poise::CreateReply::default()
        // The `IS_COMPONENTS_V2` flag must be set when using message components V2. Note that once
        // this flag is set, it cannot be unset. See the flag docs for other limitations.
        .flags(serenity::MessageFlags::IS_COMPONENTS_V2)
        .components(&components);

    ctx.send(reply).await?;

    // Set up a collector to listen for button presses.
    let serenity_ctx = ctx.serenity_context();
    while let Some(mci) = serenity::ComponentInteractionCollector::new(serenity_ctx)
        .timeout(std::time::Duration::from_mins(2))
        .filter(move |mci| mci.data.custom_id == "open_modal")
        .await
    {
        // Execute the modal once the button is pressed and parse the user answers, if submitted.
        let data =
            poise::execute_modal_on_component_interaction::<MyModal>(serenity_ctx, mci, None, None)
                .await?;

        println!("Got data: {data:?}");
    }
    Ok(())
}
