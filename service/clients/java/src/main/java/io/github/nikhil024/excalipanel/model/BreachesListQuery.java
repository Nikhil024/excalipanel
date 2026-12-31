// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What breaches.list can be asked with. */
public final class BreachesListQuery extends Thing {
    /** Only what's about something in this domain. */
    public String domain() {
        return read("domain", String.class);
    }

    public BreachesListQuery domain(String value) {
        put("domain", value);
        return this;
    }

    /** `true` has those too that are left as they are, with the reasons. */
    public Boolean left() {
        return read("left", Boolean.class);
    }

    public BreachesListQuery left(Boolean value) {
        put("left", value);
        return this;
    }

    /** Only what breaks this rule, by its id. */
    public String rule() {
        return read("rule", String.class);
    }

    public BreachesListQuery rule(String value) {
        put("rule", value);
        return this;
    }

    /** Only what's at least as severe. */
    public Severity severity() {
        return read("severity", Severity.class);
    }

    public BreachesListQuery severity(Severity value) {
        put("severity", value);
        return this;
    }

    /** A proposal. */
    public String draft() {
        return read("draft", String.class);
    }

    public BreachesListQuery draft(String value) {
        put("draft", value);
        return this;
    }

    /** A version, which can only be looked at. */
    public String version() {
        return read("version", String.class);
    }

    public BreachesListQuery version(String value) {
        put("version", value);
        return this;
    }

    /** The `next` of the page before. */
    public String cursor() {
        return read("cursor", String.class);
    }

    public BreachesListQuery cursor(String value) {
        put("cursor", value);
        return this;
    }

    /** How many at most, up to 200. Without it 50. */
    public Long limit() {
        return read("limit", Long.class);
    }

    public BreachesListQuery limit(Long value) {
        put("limit", value);
        return this;
    }
}
