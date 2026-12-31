// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What's checked. */
public final class RuleCheck extends Thing {
    public String kind() {
        return read("kind", String.class);
    }

    public RuleCheck kind(String value) {
        put("kind", value);
        return this;
    }

    public String like() {
        return read("like", String.class);
    }

    public RuleCheck like(String value) {
        put("like", value);
        return this;
    }

    public Boolean not() {
        return read("not", Boolean.class);
    }

    public RuleCheck not(Boolean value) {
        put("not", value);
        return this;
    }

    public WhichObjects of() {
        return read("of", WhichObjects.class);
    }

    public RuleCheck of(WhichObjects value) {
        put("of", value);
        return this;
    }

    public WhichObjects from() {
        return read("from", WhichObjects.class);
    }

    public RuleCheck from(WhichObjects value) {
        put("from", value);
        return this;
    }

    public Boolean only() {
        return read("only", Boolean.class);
    }

    public RuleCheck only(Boolean value) {
        put("only", value);
        return this;
    }

    /** Only connections of these kinds. All of them if there are none. */
    public List<Relation> relations() {
        return readList("relations", Relation.class);
    }

    public RuleCheck relations(List<Relation> value) {
        put("relations", value);
        return this;
    }

    public WhichObjects to() {
        return read("to", WhichObjects.class);
    }

    public RuleCheck to(WhichObjects value) {
        put("to", value);
        return this;
    }

    public Long most() {
        return read("most", Long.class);
    }

    public RuleCheck most(Long value) {
        put("most", value);
        return this;
    }

    public List<LineNeed> needs() {
        return readList("needs", LineNeed.class);
    }

    public RuleCheck needs(List<LineNeed> value) {
        put("needs", value);
        return this;
    }

    public String group() {
        return read("group", String.class);
    }

    public RuleCheck group(String value) {
        put("group", value);
        return this;
    }

    public List<String> tags() {
        return readList("tags", String.class);
    }

    public RuleCheck tags(List<String> value) {
        put("tags", value);
        return this;
    }

    public List<Ring> rings() {
        return readList("rings", Ring.class);
    }

    public RuleCheck rings(List<Ring> value) {
        put("rings", value);
        return this;
    }

    public List<String> technologies() {
        return readList("technologies", String.class);
    }

    public RuleCheck technologies(List<String> value) {
        put("technologies", value);
        return this;
    }

    public WhatIsCounted what() {
        return read("what", WhatIsCounted.class);
    }

    public RuleCheck what(WhatIsCounted value) {
        put("what", value);
        return this;
    }

    /** Is in each of them. */
    public String always() {
        return read("always", String.class);
    }

    public RuleCheck always(String value) {
        put("always", value);
        return this;
    }

    public String files() {
        return read("files", String.class);
    }

    public RuleCheck files(String value) {
        put("files", value);
        return this;
    }

    /** Is in none of them. */
    public String never() {
        return read("never", String.class);
    }

    public RuleCheck never(String value) {
        put("never", value);
        return this;
    }

    public List<String> modules() {
        return readList("modules", String.class);
    }

    public RuleCheck modules(List<String> value) {
        put("modules", value);
        return this;
    }

    public String paths() {
        return read("paths", String.class);
    }

    public RuleCheck paths(String value) {
        put("paths", value);
        return this;
    }
}
