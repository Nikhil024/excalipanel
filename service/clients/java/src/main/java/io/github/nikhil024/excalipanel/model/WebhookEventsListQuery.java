// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What webhookEvents.list can be asked with. */
public final class WebhookEventsListQuery extends Thing {
    public String landscape() {
        return read("landscape", String.class);
    }

    public WebhookEventsListQuery landscape(String value) {
        put("landscape", value);
        return this;
    }

    /** `waiting`, `delivered`, `failed` or `stopped`. */
    public String state() {
        return read("state", String.class);
    }

    public WebhookEventsListQuery state(String value) {
        put("state", value);
        return this;
    }

    /** Such as `object.changed`. */
    public String type() {
        return read("type", String.class);
    }

    public WebhookEventsListQuery type(String value) {
        put("type", value);
        return this;
    }

    public String webhook() {
        return read("webhook", String.class);
    }

    public WebhookEventsListQuery webhook(String value) {
        put("webhook", value);
        return this;
    }

    /** The `next` of the page before. */
    public String cursor() {
        return read("cursor", String.class);
    }

    public WebhookEventsListQuery cursor(String value) {
        put("cursor", value);
        return this;
    }

    /** How many at most, up to 200. Without it 50. */
    public Long limit() {
        return read("limit", Long.class);
    }

    public WebhookEventsListQuery limit(Long value) {
        put("limit", value);
        return this;
    }
}
