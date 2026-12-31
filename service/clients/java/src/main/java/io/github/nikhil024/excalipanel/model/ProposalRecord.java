// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** A proposal, without the model in it. */
public final class ProposalRecord extends Thing {
    /** How many approvals count, and how many there have to be. */
    public Long approvals() {
        return read("approvals", Long.class);
    }

    public ProposalRecord approvals(Long value) {
        put("approvals", value);
        return this;
    }

    public String author() {
        return read("author", String.class);
    }

    public ProposalRecord author(String value) {
        put("author", value);
        return this;
    }

    public List<String> contributors() {
        return readList("contributors", String.class);
    }

    public ProposalRecord contributors(List<String> value) {
        put("contributors", value);
        return this;
    }

    public String description() {
        return read("description", String.class);
    }

    public ProposalRecord description(String value) {
        put("description", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public ProposalRecord id(String value) {
        put("id", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public ProposalRecord name(String value) {
        put("name", value);
        return this;
    }

    public Long needed() {
        return read("needed", Long.class);
    }

    public ProposalRecord needed(Long value) {
        put("needed", value);
        return this;
    }

    /** Of the proposal, and not of the landscape. */
    public Long revision() {
        return read("revision", Long.class);
    }

    public ProposalRecord revision(Long value) {
        put("revision", value);
        return this;
    }

    public ProposalState state() {
        return read("state", ProposalState.class);
    }

    public ProposalRecord state(ProposalState value) {
        put("state", value);
        return this;
    }
}
