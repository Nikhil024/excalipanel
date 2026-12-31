// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What deployments.list can be asked with. */
public final class DeploymentsListQuery extends Thing {
    /** Only what's of this domain. */
    public String domain() {
        return read("domain", String.class);
    }

    public DeploymentsListQuery domain(String value) {
        put("domain", value);
        return this;
    }

    /** `true` for only what's missing in an environment while it's in another one. */
    public Boolean missing() {
        return read("missing", Boolean.class);
    }

    public DeploymentsListQuery missing(Boolean value) {
        put("missing", value);
        return this;
    }

    /** A proposal. */
    public String draft() {
        return read("draft", String.class);
    }

    public DeploymentsListQuery draft(String value) {
        put("draft", value);
        return this;
    }

    /** A version, which can only be looked at. */
    public String version() {
        return read("version", String.class);
    }

    public DeploymentsListQuery version(String value) {
        put("version", value);
        return this;
    }

    /** The `next` of the page before. */
    public String cursor() {
        return read("cursor", String.class);
    }

    public DeploymentsListQuery cursor(String value) {
        put("cursor", value);
        return this;
    }

    /** How many at most, up to 200. Without it 50. */
    public Long limit() {
        return read("limit", Long.class);
    }

    public DeploymentsListQuery limit(Long value) {
        put("limit", value);
        return this;
    }
}
