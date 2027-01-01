// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What a landscape asks for before anything changes in it. An admin decides it. */
public final class Rules extends Thing {
    /** How many people have to approve one, from 0 to 5. */
    public Long approvals() {
        return read("approvals", Long.class);
    }

    public Rules approvals(Long value) {
        put("approvals", value);
        return this;
    }

    /** The model is only changed by merging proposals. */
    public Boolean onlyProposals() {
        return read("onlyProposals", Boolean.class);
    }

    public Rules onlyProposals(Boolean value) {
        put("onlyProposals", value);
        return this;
    }

    /** Each team that owns something that's changed has to approve it. */
    public Boolean owners() {
        return read("owners", Boolean.class);
    }

    public Rules owners(Boolean value) {
        put("owners", value);
        return this;
    }
}
