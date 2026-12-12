use serenity::all::{Context, GuildId, Message, Permissions, RoleId};

use super::reply::reply;

pub async fn is_manager(ctx: &Context, msg: &Message, guild: GuildId) -> bool {
    let allowed = has_permission(ctx, msg, guild);
    if !allowed {
        reply(ctx, msg, "You need the Manage Server permission for that.").await;
    }
    allowed
}

fn has_permission(ctx: &Context, msg: &Message, guild: GuildId) -> bool {
    let everyone = RoleId::new(guild.get());
    let needed = Permissions::ADMINISTRATOR | Permissions::MANAGE_GUILD;
    let Some(server) = ctx.cache.guild(guild) else {
        return false;
    };
    let own = msg.member.iter().flat_map(|member| &member.roles);
    server.owner_id == msg.author.id
        || own
            .chain([&everyone])
            .filter_map(|role| server.roles.get(role))
            .any(|role| role.permissions.intersects(needed))
}
