The following examples aim to demonstrate the capabilities of Poise and how its features are meant to be used.

**Note:** You must set the `DISCORD_TOKEN` environmental variable to your bot token for the
examples to work as written.

| Example | Description |
| --- | --- |
| [advanced_cooldowns] | Demonstrates how to use manual cooldowns by setting a custom cooldown for a specific user. |
| [basic_structure] | Showcases the basics of Poise: `FrameworkOptions`, creating and accessing the data struct, defining commands, and sending responses. |
| [feature_showcase] | Kitchen sink demonstration of many of Poise's features. Each file showcases one feature using one or more example commands. |
| [fluent_localization] | Example implementation of localization as might be suitable for large-scale bots, using the [Fluent localization framework]. |
| [generic_commands] | Abbreviated example of how to make Poise-annotated command functions generic over the user data type or error type. |
| [invocation_data] | Small example to test and demonstrate how `Context::invocation_data` flows through the various stages of a command invocation. |
| [manual_dispatch] | Demonstrates how to circumvent `poise::Framework` and invoke Poise's event dispatch functions manually. This is useful only in special cases. |
| [quickstart] | Contains the quickstart code from the crate root docs. It is stored here so that it can be automatically tested using `cargo check --example quickstart`. |

> **Tip:** Since Poise is built to work with Serenity, many of the Serenity examples may also be helpful: [Check the repo.]

[advanced_cooldowns]: ./advanced_cooldowns/
[basic_structure]: ./basic_structure/
[feature_showcase]: ./feature_showcase/
[fluent_localization]: ./fluent_localization/
[Fluent localization framework]: https://projectfluent.org/
[generic_commands]: ./generic_commands/
[invocation_data]: ./invocation_data/
[manual_dispatch]: ./manual_dispatch/
[quickstart]: ./quickstart/
[Check the repo.]: https://github.com/serenity-rs/serenity
