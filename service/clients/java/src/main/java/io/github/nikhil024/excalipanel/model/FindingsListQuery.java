// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What findings.list can be asked with. */
public final class FindingsListQuery extends Thing {
    /** Only those about something in this domain. */
    public String domain() {
        return read("domain", String.class);
    }

    public FindingsListQuery domain(String value) {
        put("domain", value);
        return this;
    }

    /** `true` has those too that people left as they are, and `false` leaves them out. */
    public Boolean left() {
        return read("left", Boolean.class);
    }

    public FindingsListQuery left(Boolean value) {
        put("left", value);
        return this;
    }

    /** Only what this rule finds. */
    public Rule rule() {
        return read("rule", Rule.class);
    }

    public FindingsListQuery rule(Rule value) {
        put("rule", value);
        return this;
    }

    /** Only those that are at least as severe. */
    public Severity severity() {
        return read("severity", Severity.class);
    }

    public FindingsListQuery severity(Severity value) {
        put("severity", value);
        return this;
    }

    /** A proposal. */
    public String draft() {
        return read("draft", String.class);
    }

    public FindingsListQuery draft(String value) {
        put("draft", value);
        return this;
    }

    /** A version, which can only be looked at. */
    public String version() {
        return read("version", String.class);
    }

    public FindingsListQuery version(String value) {
        put("version", value);
        return this;
    }

    /** The `next` of the page before. */
    public String cursor() {
        return read("cursor", String.class);
    }

    public FindingsListQuery cursor(String value) {
        put("cursor", value);
        return this;
    }

    /** How many at most, up to 200. Without it 50. */
    public Long limit() {
        return read("limit", Long.class);
    }

    public FindingsListQuery limit(Long value) {
        put("limit", value);
        return this;
    }
}
