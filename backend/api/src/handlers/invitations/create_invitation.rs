use crate::{
    Arcadia, middlewares::auth_middleware::Authdata, services::email_service::EmailService,
};
use actix_web::{
    HttpRequest, HttpResponse,
    web::{Data, Json},
};
use arcadia_common::error::{Error, Result};
use arcadia_storage::models::{
    invitation::{Invitation, SentInvitation},
    user::UserPermission,
};

#[derive(serde::Serialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
enum EmailStatus {
    Disabled,
    Accepted,
    Failed,
}

#[derive(serde::Serialize, utoipa::ToSchema)]
struct CreatedInvitation {
    #[serde(flatten)]
    invitation: Invitation,
    email_status: EmailStatus,
}

#[utoipa::path(
    post,
    operation_id = "Create invitation",
    tag = "Invitation",
    path = "/api/invitations",
    security(
      ("http" = ["Bearer"])
    ),
    responses(
        (status = 201, description = "Invitation created with SMTP submission status", body=CreatedInvitation),
    )
)]
pub async fn exec(
    invitation: Json<SentInvitation>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<HttpResponse> {
    // inviting an applicant accepts their application, which is a staff decision
    if invitation.user_application_id.is_some() {
        arc.pool
            .require_permission(user.sub, &UserPermission::UpdateUserApplication, req.path())
            .await?;
    }

    let current_user = arc.pool.find_user_with_id(user.sub).await?;
    if current_user.invitations <= 0 {
        return Err(Error::NoInvitationsAvailable);
    }

    let invitation_expiration_days = arc.settings.lock().invitation_expiration_days;

    let created_invitation = arc
        .pool
        .create_invitation(&invitation, current_user.id, invitation_expiration_days)
        .await?;

    let email_status = if !arc.emails_enabled() {
        EmailStatus::Disabled
    } else if let Ok(email_service) = EmailService::new(&arc) {
        if email_service
            .send_invitation_email(
                &invitation.receiver_email,
                &current_user.username,
                &created_invitation.invitation_key,
                &invitation.message,
                invitation_expiration_days,
            )
            .await
            .is_err()
        {
            log::warn!(
                "SMTP submission failed for invitation {}",
                created_invitation.id
            );
            EmailStatus::Failed
        } else {
            EmailStatus::Accepted
        }
    } else {
        log::warn!("Could not initialize invitation mailer");
        EmailStatus::Failed
    };

    Ok(HttpResponse::Created().json(CreatedInvitation {
        invitation: created_invitation,
        email_status,
    }))
}
