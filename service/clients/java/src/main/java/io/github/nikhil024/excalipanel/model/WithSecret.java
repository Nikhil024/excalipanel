// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** A webhook with what signatures are checked with. It's told this once. */
public final class WithSecret extends Thing {
    public Boolean active() {
        return read("active", Boolean.class);
    }

    public WithSecret active(Boolean value) {
        put("active", value);
        return this;
    }

    public Long created() {
        return read("created", Long.class);
    }

    public WithSecret created(Long value) {
        put("created", value);
        return this;
    }

    public List<String> events() {
        return readList("events", String.class);
    }

    public WithSecret events(List<String> value) {
        put("events", value);
        return this;
    }

    /** Since when nothing gets through. */
    public Long failing() {
        return read("failing", Long.class);
    }

    public WithSecret failing(Long value) {
        put("failing", value);
        return this;
    }

    public WebhookForm form() {
        return read("form", WebhookForm.class);
    }

    public WithSecret form(WebhookForm value) {
        put("form", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public WithSecret id(String value) {
        put("id", value);
        return this;
    }

    /** Null for all of them, also those that come later. */
    public List<String> landscapes() {
        return readList("landscapes", String.class);
    }

    public WithSecret landscapes(List<String> value) {
        put("landscapes", value);
        return this;
    }

    public String madeBy() {
        return read("madeBy", String.class);
    }

    public WithSecret madeBy(String value) {
        put("madeBy", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public WithSecret name(String value) {
        put("name", value);
        return this;
    }

    /** If the server turned it off: `failing` as nothing got through for too long, `gone` as the answer was 410, or `secret-gone` as the server can't make its secret any more. */
    public String offWhy() {
        return read("offWhy", String.class);
    }

    public WithSecret offWhy(String value) {
        put("offWhy", value);
        return this;
    }

    /** Until when it's also signed with the secret before this one. */
    public Long oldEnds() {
        return read("oldEnds", Long.class);
    }

    public WithSecret oldEnds(Long value) {
        put("oldEnds", value);
        return this;
    }

    /** Missing if it's the same request again, with an `Idempotency-Key`. */
    public String secret() {
        return read("secret", String.class);
    }

    public WithSecret secret(String value) {
        put("secret", value);
        return this;
    }

    /** Whether it also has what people wrote. */
    public Boolean texts() {
        return read("texts", Boolean.class);
    }

    public WithSecret texts(Boolean value) {
        put("texts", value);
        return this;
    }

    /** For Slack, Teams and Discord only the server, as the rest is a secret. */
    public String url() {
        return read("url", String.class);
    }

    public WithSecret url(String value) {
        put("url", value);
        return this;
    }

    /** How many events weren't sent yet. */
    public Long waiting() {
        return read("waiting", Long.class);
    }

    public WithSecret waiting(Long value) {
        put("waiting", value);
        return this;
    }

    /** Why that is: `answered`, `no-address`, `no-connection` or `too-slow`. */
    public String why() {
        return read("why", String.class);
    }

    public WithSecret why(String value) {
        put("why", value);
        return this;
    }

    /** When something got through the last time. */
    public Long worked() {
        return read("worked", Long.class);
    }

    public WithSecret worked(Long value) {
        put("worked", value);
        return this;
    }
}
