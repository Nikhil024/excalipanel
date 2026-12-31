// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** All that a server knows of a proposal besides what's in it. */
public final class Standing extends Thing {
    /** When it was opened again after it was closed. */
    public Long again() {
        return read("again", Long.class);
    }

    public Standing again(Long value) {
        put("again", value);
        return this;
    }

    /** How many approvals count, and how many there have to be. */
    public Long approvals() {
        return read("approvals", Long.class);
    }

    public Standing approvals(Long value) {
        put("approvals", value);
        return this;
    }

    public List<Reviewer> asked() {
        return readList("asked", Reviewer.class);
    }

    public Standing asked(List<Reviewer> value) {
        put("asked", value);
        return this;
    }

    public String draft() {
        return read("draft", String.class);
    }

    public Standing draft(String value) {
        put("draft", value);
        return this;
    }

    /** Why it can't be merged yet, if that's so. In plain English. */
    public String held() {
        return read("held", String.class);
    }

    public Standing held(String value) {
        put("held", value);
        return this;
    }

    /** Who made or changed it, as far as that's known. None of them can approve it. */
    public List<String> makers() {
        return readList("makers", String.class);
    }

    public Standing makers(List<String> value) {
        put("makers", value);
        return this;
    }

    public Long needed() {
        return read("needed", Long.class);
    }

    public Standing needed(Long value) {
        put("needed", value);
        return this;
    }

    public List<OwnersSay> owners() {
        return readList("owners", OwnersSay.class);
    }

    public Standing owners(List<OwnersSay> value) {
        put("owners", value);
        return this;
    }

    /** Whether only whoever made it sees it. */
    public Boolean private_() {
        return read("private", Boolean.class);
    }

    public Standing private_(Boolean value) {
        put("private", value);
        return this;
    }

    /** Since when it's ready. */
    public Long ready() {
        return read("ready", Long.class);
    }

    public Standing ready(Long value) {
        put("ready", value);
        return this;
    }

    /** What was said, the first one first. */
    public List<Review> reviews() {
        return readList("reviews", Review.class);
    }

    public Standing reviews(List<Review> value) {
        put("reviews", value);
        return this;
    }

    public ProposalState state() {
        return read("state", ProposalState.class);
    }

    public Standing state(ProposalState value) {
        put("state", value);
        return this;
    }
}
